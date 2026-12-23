// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-airig/src/lib.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=221 | chunks=6
#[allow(dead_code)]
struct Locals57C730 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: u64,
    ptr: i64,
    v10: u64,
    v100: i64,
    v101: i64,
    v102: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i64,
    v11: u64,
    v111: i64,
    v113: i64,
    v114: u64,
    v115: i32,
    v116: i64,
    v117: i64,
    v12: i64,
    v13: i32,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: u64,
    v22: u64,
    v23: i64,
    v24: i32,
    v25: i8,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: u64,
    v32: u64,
    v33: i64,
    v34: i32,
    v35: i8,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i8,
    v41: i64,
    v42: i8,
    v43: i64,
    v44: u64,
    v45: i8,
    v47: u64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: f64,
    v51: i64,
    v52: i128,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: f64,
    v57: i128,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: u64,
    v66: i32,
    v67: f64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: u64,
    v73: i32,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: u64,
    v79: i32,
    v8: i64,
    v80: i64,
    v82: i64,
    v83: f64,
    v84: i64,
    v85: f64,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: u64,
}

// split-helper 1/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part0(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v114 = ((l.a4 as i64) as u64);
            return Some(if (l.a2 != 5_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(93);
        }
        2 => {
            return Some(3);
        }
        3 => {
            l.v96 = (l.a2.wrapping_add(8_i64));
            return Some(if (l.v96 == 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(93);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v104 = (l.a2.wrapping_add(16_i64));
            l.v86 = l.v104;
            l.v5 = (l.a2.wrapping_add(8_i64));
            return Some(7);
        }
        7 => {
            l.v6 = (l.v5.wrapping_add(360_i64));
            l.v92 = l.v5;
            l.v107 = (l.v5.wrapping_add(626_i64));
            l.v7 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v107))));
            l.v8 = -1_i64;
            return Some(8);
        }
        8 => {
            return Some(if (l.v7 == 0_i64) { 9 } else { 15 });
        }
        9 => {
            l.v8 = l.v107;
            return Some(10);
        }
        10 => {
            return Some(if (l.v86 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            return Some(93);
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v86 = (l.v86 as i64).wrapping_sub(1_i64) as i64;
            l.v5 = (l.v92.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(632_i64))));
            return Some(7);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v9 = (l.v6.wrapping_add(24_i64));
            l.v10 = ((l.v6.wrapping_add(16_i64)) as u64);
            l.v11 = (((l.v10 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v10 as i64) >= 9_i64) { 16 } else { 17 });
        }
        16 => {
            l.v10 = (9_i64 as u64);
            return Some(17);
        }
        17 => {
            l.v12 = ((l.v11 as i64).wrapping_neg());
            l.v13 = (memcmp(&[0_i64, (l.v6.wrapping_add(8_i64)), (l.v10 as i64)]) as i32);
            return Some(if ((l.v13 as i64) != 0_i64) { 18 } else { 19 });
        }
        18 => {
            l.v12 = (l.v13 as i64);
            return Some(19);
        }
        19 => {
            l.v14 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(24_i64);
            l.v6 = l.v9;
            return Some(if ((l.v14 as i64) == 1_i64) { 8 } else { 20 });
        }
        20 => {
            return Some(if ((l.v14 as i64) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(10);
        }
        22 => {
            return Some(23);
        }
        23 => {
            l.v15 = (32_i64.wrapping_mul(l.v8));
            return Some(if (((l.v92.wrapping_add(l.v15)) != 4_i64) || ((l.a5 as i64) >= (l.v15.wrapping_add((l.v92.wrapping_add(24_i64)))))) { 24 } else { 26 });
        }
        24 => {
            return Some(93);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v82 = ((l.v15.wrapping_add((l.v92.wrapping_add(16_i64)))).wrapping_add((32_i64.wrapping_mul((l.a5 as i64)))));
            l.v16 = l.v96;
            return Some(27);
        }
        27 => {
            l.v17 = (l.v16.wrapping_add(360_i64));
            l.v97 = l.v16;
            l.v93 = (l.v16.wrapping_add(626_i64));
            l.v18 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v93))));
            l.v19 = -1_i64;
            return Some(28);
        }
        28 => {
            return Some(if (l.v18 == 0_i64) { 29 } else { 35 });
        }
        29 => {
            l.v19 = l.v93;
            return Some(30);
        }
        30 => {
            return Some(if (l.v104 == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(93);
        }
        32 => {
            return Some(33);
        }
        33 => {
            l.v104 = (l.v104 as i64).wrapping_sub(1_i64) as i64;
            l.v16 = (l.v97.wrapping_add(((8_i64.wrapping_mul(l.v19)).wrapping_add(632_i64))));
            return Some(27);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v20 = (l.v17.wrapping_add(24_i64));
            l.v21 = ((l.v17.wrapping_add(16_i64)) as u64);
            l.v22 = (((l.v21 as i64).wrapping_sub(11_i64)) as u64);
            return Some(if ((l.v21 as i64) >= 11_i64) { 36 } else { 37 });
        }
        36 => {
            l.v21 = (11_i64 as u64);
            return Some(37);
        }
        37 => {
            l.v23 = ((l.v22 as i64).wrapping_neg());
            l.v24 = (memcmp(&[0_i64, (l.v17.wrapping_add(8_i64)), (l.v21 as i64)]) as i32);
            return Some(if ((l.v24 as i64) != 0_i64) { 38 } else { 39 });
        }
        38 => {
            l.v23 = (l.v24 as i64);
            return Some(39);
        }
        39 => {
            l.v25 = (((if (l.v23 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v23 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v19 = (l.v19 as i64).wrapping_add(1_i64) as i64;
            l.v18 = (l.v18 as i64).wrapping_sub(24_i64);
            l.v17 = l.v20;
            return Some(if ((l.v25 as i64) == 1_i64) { 28 } else { 40 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part1(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if ((l.v25 as i64) != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(30);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if (l.v82 != 5_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(93);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v26 = (l.v82.wrapping_add(8_i64));
            return Some(if (l.v26 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(93);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v98 = ((32_i64.wrapping_mul(l.v19)).wrapping_add(l.v97));
            l.v87 = (l.v82.wrapping_add(16_i64));
            return Some(50);
        }
        50 => {
            l.v27 = (l.v26.wrapping_add(360_i64));
            l.v94 = l.v26;
            l.v108 = (l.v26.wrapping_add(626_i64));
            l.v28 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v108))));
            l.v29 = -1_i64;
            return Some(51);
        }
        51 => {
            return Some(if (l.v28 == 0_i64) { 52 } else { 58 });
        }
        52 => {
            l.v29 = l.v108;
            return Some(53);
        }
        53 => {
            return Some(if (l.v87 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(93);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v87 = (l.v87 as i64).wrapping_sub(1_i64) as i64;
            l.v26 = (l.v94.wrapping_add(((8_i64.wrapping_mul(l.v29)).wrapping_add(632_i64))));
            return Some(50);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v30 = (l.v27.wrapping_add(24_i64));
            l.v31 = ((l.v27.wrapping_add(16_i64)) as u64);
            l.v32 = (((l.v31 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v31 as i64) >= 10_i64) { 59 } else { 60 });
        }
        59 => {
            l.v31 = (10_i64 as u64);
            return Some(60);
        }
        60 => {
            l.v33 = ((l.v32 as i64).wrapping_neg());
            l.v34 = (memcmp(&[0_i64, (l.v27.wrapping_add(8_i64)), (l.v31 as i64)]) as i32);
            return Some(if ((l.v34 as i64) != 0_i64) { 61 } else { 62 });
        }
        61 => {
            l.v33 = (l.v34 as i64);
            return Some(62);
        }
        62 => {
            l.v35 = (((if (l.v33 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v33 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v29 = (l.v29 as i64).wrapping_add(1_i64) as i64;
            l.v28 = (l.v28 as i64).wrapping_sub(24_i64);
            l.v27 = l.v30;
            return Some(if ((l.v35 as i64) == 1_i64) { 51 } else { 63 });
        }
        63 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 64 } else { 66 });
        }
        64 => {
            return Some(53);
        }
        65 => {
            return Some(66);
        }
        66 => {
            l.v36 = (32_i64.wrapping_mul(l.v29));
            return Some(if ((l.v94.wrapping_add(l.v36)) != 2_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(93);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(if ((l.v36.wrapping_add((l.v94.wrapping_add(8_i64)))) != 0_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(93);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(if (l.v98 != 4_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(93);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(if ((l.v36.wrapping_add((l.v94.wrapping_add(16_i64)))) >= (l.v98.wrapping_add(24_i64))) { 76 } else { 78 });
        }
        76 => {
            return Some(93);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v37 = sub_177ccd0(&[0_i64, 4_i64]);
            return Some(if (l.v37 == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(93);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part2(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d7d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if (l.v37 != 3_i64) { 82 } else { 84 });
        }
        82 => {
            return Some(93);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v38 = sub_57d7d0(&[(l.v37.wrapping_add(16_i64)), (l.v37.wrapping_add(24_i64))]);
            l.v39 = sub_177ccd0(&[0_i64, 13_i64]);
            return Some(if ((l.v39 == 0_i64) || ((l.v39 != 2_i64) || ((l.v39.wrapping_add(8_i64)) != 0_i64))) { 85 } else { 87 });
        }
        85 => {
            return Some(93);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v95 = 4_i64;
            l.v40 = (1_i64 as i8);
            l.v41 = (l.v39.wrapping_add(16_i64));
            return Some(if ((l.v41.wrapping_sub(5125_i64)) < 2_i64) { 88 } else { 89 });
        }
        88 => {
            l.v42 = (1_i64 as i8);
            return Some(97);
        }
        89 => {
            return Some(if (l.v41 == 5121_i64) { 90 } else { 91 });
        }
        90 => {
            l.v95 = 1_i64;
            l.v40 = (0_i64 as i8);
            return Some(96);
        }
        91 => {
            return Some(if (l.v41 != 5123_i64) { 92 } else { 95 });
        }
        92 => {
            return Some(93);
        }
        93 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v95 = 2_i64;
            return Some(96);
        }
        96 => {
            l.v42 = (0_i64 as i8);
            return Some(97);
        }
        97 => {
            return Some(if (l.v38 == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(93);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v43 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if ((l.v43 != 0_i64) && ((l.v43 == 2_i64) && ((l.v43.wrapping_add(8_i64)) == 0_i64))) { 101 } else { 102 });
        }
        101 => {
            l.v44 = ((l.v43.wrapping_add(16_i64)) as u64);
            l.v45 = (1_i64 as i8);
            return Some(103);
        }
        102 => {
            l.v45 = (0_i64 as i8);
            return Some(103);
        }
        103 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v47 = (((l.v44 as i64).wrapping_shr((0_i64 as u32))) as u64);
            return Some(if ((l.v44 as i64) == 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v47 = (l.v38 as u64);
            return Some(105);
        }
        105 => {
            return Some(if ((l.v45 as i64) == 0_i64) { 106 } else { 107 });
        }
        106 => {
            l.v47 = (l.v38 as u64);
            return Some(107);
        }
        107 => {
            l.v99 = ((l.v47 as i64) as u64);
            l.v48 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if ((l.v48 != 0_i64) && (l.v48 == 2_i64)) { 108 } else { 119 });
        }
        108 => {
            l.v49 = (l.v48.wrapping_add(8_i64));
            return Some(if (l.v49 == 2_i64) { 109 } else { 110 });
        }
        109 => {
            l.v50 = ((l.v48.wrapping_add(16_i64)) as f64);
            return Some(114);
        }
        110 => {
            return Some(if (l.v49 == 1_i64) { 111 } else { 112 });
        }
        111 => {
            l.v50 = ((l.v48.wrapping_add(16_i64)) as f64);
            return Some(113);
        }
        112 => {
            l.v52 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v48.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v50 = (((_mm_unpackhi_pd(&[(l.v52 as i64), (l.v52 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v52 as i64).wrapping_add(0_i64)))) as f64);
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            l.v53 = 0_i64;
            return Some(if ((l.v50 as i64) >= ((0.0_f64).to_bits() as i64)) { 115 } else { 116 });
        }
        115 => {
            l.v53 = (l.v50 as i64);
            return Some(116);
        }
        116 => {
            l.v51 = -1_i64;
            return Some(if ((l.v50 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 117 } else { 118 });
        }
        117 => {
            l.v51 = l.v53;
            return Some(118);
        }
        118 => {
            return Some(120);
        }
        119 => {
            l.v51 = 0_i64;
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part3(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v54 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if ((l.v54 != 0_i64) && (l.v54 == 2_i64)) { 121 } else { 132 });
        }
        121 => {
            l.v55 = (l.v54.wrapping_add(8_i64));
            return Some(if (l.v55 == 2_i64) { 122 } else { 123 });
        }
        122 => {
            l.v56 = ((l.v54.wrapping_add(16_i64)) as f64);
            return Some(127);
        }
        123 => {
            return Some(if (l.v55 == 1_i64) { 124 } else { 125 });
        }
        124 => {
            l.v56 = ((l.v54.wrapping_add(16_i64)) as f64);
            return Some(126);
        }
        125 => {
            l.v57 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v54.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v56 = (((_mm_unpackhi_pd(&[(l.v57 as i64), (l.v57 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v57 as i64).wrapping_add(0_i64)))) as f64);
            return Some(126);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v58 = 0_i64;
            return Some(if ((l.v56 as i64) >= ((0.0_f64).to_bits() as i64)) { 128 } else { 129 });
        }
        128 => {
            l.v58 = (l.v56 as i64);
            return Some(129);
        }
        129 => {
            l.v59 = -1_i64;
            return Some(if ((l.v56 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 130 } else { 131 });
        }
        130 => {
            l.v59 = l.v58;
            return Some(131);
        }
        131 => {
            l.v88 = l.v59;
            return Some(133);
        }
        132 => {
            l.v88 = 0_i64;
            return Some(133);
        }
        133 => {
            l.v60 = sub_177ccd0(&[0_i64, 5_i64]);
            return Some(if ((l.v60 == 0_i64) || ((l.v60 != 2_i64) || ((l.v60.wrapping_add(8_i64)) != 0_i64))) { 134 } else { 136 });
        }
        134 => {
            return Some(93);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v109 = (l.v60.wrapping_add(16_i64));
            let _ = sub_57d740(&[(l.v115 as i64), (l.v38.wrapping_mul(l.v109))]);
            return Some(if ((l.v115 as i64) == 1_i64) { 137 } else { 143 });
        }
        137 => {
            let _ = sub_16c973(&[l.v116, l.v117]);
            return Some(138);
        }
        138 => {
            return Some(if (l.v41 != 5123_i64) { 139 } else { 142 });
        }
        139 => {
            return Some(if (l.v41 == 5126_i64) { 140 } else { 141 });
        }
        140 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(141);
        }
        141 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(142);
        }
        142 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(143);
        }
        143 => {
            l.v61 = l.v117;
            l.v111 = l.v116;
            l.ptr = l.v117;
            l.v113 = 0_i64;
            return Some(if (l.v109 != 0_i64) { 144 } else { 218 });
        }
        144 => {
            return Some(if ((l.v40 as i64) != 0_i64) { 145 } else { 196 });
        }
        145 => {
            return Some(if ((l.v42 as i64) != 0_i64) { 146 } else { 171 });
        }
        146 => {
            l.v89 = (l.v51.wrapping_add(l.v88));
            l.v100 = (l.v95.wrapping_mul((l.v99 as i64)));
            l.v62 = 0_i64;
            l.v105 = 0_i64;
            return Some(147);
        }
        147 => {
            l.v105 = (l.v105 as i64).wrapping_add(1_i64) as i64;
            l.v63 = l.v89;
            l.v64 = 0_i64;
            return Some(148);
        }
        148 => {
            return Some(if true { 149 } else { 170 });
        }
        149 => {
            l.v65 = ((l.v63.wrapping_add(l.v95)) as u64);
            return Some(if (((if (l.v63 as u64).overflowing_add(l.v95 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || ((l.v65 as i64) > (l.v114 as i64))) { 150 } else { 152 });
        }
        150 => {
            return Some(170);
        }
        151 => {
            return Some(152);
        }
        152 => {
            return Some(if (l.v41 == 5121_i64) { 153 } else { 154 });
        }
        153 => {
            l.v67 = ((l.a3.wrapping_add(l.v63)) as f64);
            return Some(161);
        }
        154 => {
            return Some(if (l.v41 == 5126_i64) { 155 } else { 156 });
        }
        155 => {
            l.v67 = ((l.a3.wrapping_add(l.v63)) as f64);
            return Some(160);
        }
        156 => {
            return Some(if (l.v41 == 5123_i64) { 157 } else { 158 });
        }
        157 => {
            l.v66 = ((l.a3.wrapping_add(l.v63)) as i32);
            return Some(159);
        }
        158 => {
            l.v66 = ((l.a3.wrapping_add(l.v63)) as i32);
            return Some(159);
        }
        159 => {
            l.v67 = ((l.v66 as i64) as f64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part4(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v83 = ((l.v67 as i64) as f64);
            return Some(if ((l.v62.wrapping_add(l.v64)) == l.v111) { 162 } else { 163 });
        }
        162 => {
            let _ = sub_177620(&[l.v111]);
            l.v61 = l.ptr;
            return Some(163);
        }
        163 => {
            l.v68 = (l.v64.wrapping_add(1_i64));
            let _ = ((l.v61.wrapping_add((l.v62.wrapping_add(l.v64)))), (l.v83 as i64));
            l.v113 = (l.v62.wrapping_add((l.v64.wrapping_add(1_i64))));
            l.v63 = (l.v65 as i64);
            l.v64 = l.v68;
            return Some(if (l.v38 == l.v68) { 164 } else { 169 });
        }
        164 => {
            l.v62 = (l.v62 as i64).wrapping_add(l.v68);
            l.v89 = (l.v89 as i64).wrapping_add(l.v100);
            return Some(if (l.v105 != l.v109) { 165 } else { 167 });
        }
        165 => {
            return Some(147);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(219);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(148);
        }
        170 => {
            return Some(195);
        }
        171 => {
            l.v91 = (l.v51.wrapping_add(l.v88));
            l.v102 = (l.v95.wrapping_mul((l.v99 as i64)));
            l.v75 = 0_i64;
            l.v106 = 0_i64;
            return Some(172);
        }
        172 => {
            l.v106 = (l.v106 as i64).wrapping_add(1_i64) as i64;
            l.v76 = l.v91;
            l.v77 = 0_i64;
            return Some(173);
        }
        173 => {
            return Some(if true { 174 } else { 194 });
        }
        174 => {
            l.v78 = ((l.v76.wrapping_add(l.v95)) as u64);
            return Some(if (((if (l.v76 as u64).overflowing_add(l.v95 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || ((l.v78 as i64) > (l.v114 as i64))) { 175 } else { 177 });
        }
        175 => {
            return Some(194);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(match l.v41 {
                5121_i64 => 179, /* unrecovered variant at 0x57c730 */
                5123_i64 => 181, /* unrecovered variant at 0x57c730 */
                5126_i64 => 183, /* unrecovered variant at 0x57c730 */
                _ => 184, /* unrecovered default arm at 0x57c730 */
            });
        }
        178 => {
            return Some(179);
        }
        179 => {
            l.v79 = ((l.a3.wrapping_add(l.v76)) as i32);
            return Some(185);
        }
        180 => {
            return Some(181);
        }
        181 => {
            l.v79 = ((l.a3.wrapping_add(l.v76)) as i32);
            return Some(185);
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = sub_172658(&[2_i64, 2_i64, 0_i64]);
            return Some(184);
        }
        184 => {
            let _ = sub_172658(&[2_i64, 2_i64, 0_i64]);
            return Some(185);
        }
        185 => {
            l.v85 = ((l.v79 as i64) as f64);
            return Some(if ((l.v75.wrapping_add(l.v77)) == l.v111) { 186 } else { 187 });
        }
        186 => {
            let _ = sub_177620(&[l.v111]);
            l.v61 = l.ptr;
            return Some(187);
        }
        187 => {
            l.v80 = (l.v77.wrapping_add(1_i64));
            let _ = ((l.v61.wrapping_add((l.v75.wrapping_add(l.v77)))), (l.v85 as i64));
            l.v113 = (l.v75.wrapping_add((l.v77.wrapping_add(1_i64))));
            l.v76 = (l.v78 as i64);
            l.v77 = l.v80;
            return Some(if (l.v38 == l.v80) { 188 } else { 193 });
        }
        188 => {
            l.v75 = (l.v75 as i64).wrapping_add(l.v80);
            l.v91 = (l.v91 as i64).wrapping_add(l.v102);
            return Some(if (l.v106 != l.v109) { 189 } else { 191 });
        }
        189 => {
            return Some(172);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(219);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(173);
        }
        194 => {
            return Some(195);
        }
        195 => {
            return Some(215);
        }
        196 => {
            l.v90 = (l.v51.wrapping_add(l.v88));
            l.v101 = (l.v95.wrapping_mul((l.v99 as i64)));
            l.v69 = 0_i64;
            l.v84 = 0_i64;
            return Some(197);
        }
        197 => {
            l.v84 = (l.v84 as i64).wrapping_add(1_i64) as i64;
            l.v70 = l.v90;
            l.v71 = 0_i64;
            return Some(198);
        }
        198 => {
            return Some(if true { 199 } else { 214 });
        }
        199 => {
            l.v72 = ((l.v70.wrapping_add(l.v95)) as u64);
            return Some(if (((if (l.v70 as u64).overflowing_add(l.v95 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64) || ((l.v72 as i64) > (l.v114 as i64))) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x57c730 | source=crates/kr-airig/src/lib.rs:144 | blocks=200..221
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57c730_part5(l: &mut Locals57C730, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(214);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(if (l.v41 != 5121_i64) { 203 } else { 205 });
        }
        203 => {
            return Some(138);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v73 = ((l.a3.wrapping_add(l.v70)) as i32);
            return Some(if ((l.v69.wrapping_add(l.v71)) == l.v111) { 206 } else { 207 });
        }
        206 => {
            let _ = sub_177620(&[l.v111]);
            l.v61 = l.ptr;
            return Some(207);
        }
        207 => {
            l.v74 = (l.v71.wrapping_add(1_i64));
            let _ = ((l.v61.wrapping_add((l.v69.wrapping_add(l.v71)))), (l.v73 as i64));
            l.v113 = (l.v69.wrapping_add((l.v71.wrapping_add(1_i64))));
            l.v70 = (l.v72 as i64);
            l.v71 = l.v74;
            return Some(if (l.v38 == l.v74) { 208 } else { 213 });
        }
        208 => {
            l.v69 = (l.v69 as i64).wrapping_add(l.v74);
            l.v90 = (l.v90 as i64).wrapping_add(l.v101);
            return Some(if (l.v84 != l.v109) { 209 } else { 211 });
        }
        209 => {
            return Some(197);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(219);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(198);
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = (l.a1, -1_i64);
            return Some(if (l.v111 != 0_i64) { 216 } else { 217 });
        }
        216 => {
            let _ = free(&[l.ptr]);
            return Some(217);
        }
        217 => {
            return Some(220);
        }
        218 => {
            return Some(219);
        }
        219 => {
            let _ = ((l.a1.wrapping_add(2_i64)), l.v113);
            let _ = (l.a1, l.v111);
            let _ = ((l.a1.wrapping_add(1_i64)), l.ptr);
            return Some(220);
        }
        220 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x57c730 | size=2566B | source=crates/kr-airig/src/lib.rs:144
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:144 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57c730(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: u64) {
    let mut l = Locals57C730 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        v10: 0_u64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_u64,
        v111: 0_i64,
        v113: 0_i64,
        v114: 0_u64,
        v115: 0_i32,
        v116: 0_i64,
        v117: 0_i64,
        v12: 0_i64,
        v13: 0_i32,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0_i64,
        v24: 0_i32,
        v25: 0_i8,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_u64,
        v32: 0_u64,
        v33: 0_i64,
        v34: 0_i32,
        v35: 0_i8,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i8,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i8,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0.0_f64,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0.0_f64,
        v57: 0_i128,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_u64,
        v66: 0_i32,
        v67: 0.0_f64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i32,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i32,
        v8: 0_i64,
        v80: 0_i64,
        v82: 0_i64,
        v83: 0.0_f64,
        v84: 0_i64,
        v85: 0.0_f64,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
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
            0 => sub_57c730_part0(&mut l, _pc),
            1 => sub_57c730_part1(&mut l, _pc),
            2 => sub_57c730_part2(&mut l, _pc),
            3 => sub_57c730_part3(&mut l, _pc),
            4 => sub_57c730_part4(&mut l, _pc),
            5 => sub_57c730_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x57d140 | source=crates/kr-airig/src/lib.rs:170 | blocks=132 | chunks=4
#[allow(dead_code)]
struct Locals57D140 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: u64,
    a5: i64,
    ptr: i64,
    v10: u64,
    v11: u64,
    v12: i64,
    v13: i32,
    v14: i8,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i8,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: f64,
    v26: i64,
    v27: i128,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: f64,
    v32: i64,
    v33: i128,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v48: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: u64,
    v53: u64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i32,
    v58: i64,
    v59: i64,
    v6: i64,
    v7: i64,
    v8: i64,
    v9: i64,
}

// split-helper 1/4 | addr=0x57d140 | source=crates/kr-airig/src/lib.rs:170 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57d140_part0(l: &mut Locals57D140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if (l.a5 == 0_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(34);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(if (l.a5 != 2_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(34);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(if ((l.a5.wrapping_add(8_i64)) != 0_i64) { 7 } else { 9 });
        }
        7 => {
            return Some(34);
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v52 = ((l.a4 as i64) as u64);
            return Some(if (l.a2 != 5_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(34);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v5 = (l.a2.wrapping_add(8_i64));
            return Some(if (l.v5 == 0_i64) { 13 } else { 15 });
        }
        13 => {
            return Some(34);
        }
        14 => {
            return Some(15);
        }
        15 => {
            l.v51 = l.a1;
            l.v53 = ((l.a5.wrapping_add(16_i64)) as u64);
            l.v55 = l.a2;
            l.v54 = (l.a2.wrapping_add(16_i64));
            return Some(16);
        }
        16 => {
            l.v6 = (l.v5.wrapping_add(360_i64));
            l.v45 = l.v5;
            l.v56 = (l.v5.wrapping_add(626_i64));
            l.v7 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v56))));
            l.v8 = -1_i64;
            return Some(17);
        }
        17 => {
            return Some(if (l.v7 == 0_i64) { 18 } else { 24 });
        }
        18 => {
            l.v8 = l.v56;
            l.a1 = l.v51;
            return Some(19);
        }
        19 => {
            return Some(if (l.v54 == 0_i64) { 20 } else { 22 });
        }
        20 => {
            return Some(34);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v54 = (l.v54 as i64).wrapping_sub(1_i64) as i64;
            l.v5 = (l.v45.wrapping_add(((8_i64.wrapping_mul(l.v8)).wrapping_add(632_i64))));
            return Some(16);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v9 = (l.v6.wrapping_add(24_i64));
            l.v10 = ((l.v6.wrapping_add(16_i64)) as u64);
            l.v11 = (((l.v10 as i64).wrapping_sub(9_i64)) as u64);
            return Some(if ((l.v10 as i64) >= 9_i64) { 25 } else { 26 });
        }
        25 => {
            l.v10 = (9_i64 as u64);
            return Some(26);
        }
        26 => {
            l.v12 = ((l.v11 as i64).wrapping_neg());
            l.v13 = (memcmp(&[0_i64, (l.v6.wrapping_add(8_i64)), (l.v10 as i64)]) as i32);
            return Some(if ((l.v13 as i64) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            l.v12 = (l.v13 as i64);
            return Some(28);
        }
        28 => {
            l.v14 = (((if (l.v12 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v12 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v8 = (l.v8 as i64).wrapping_add(1_i64) as i64;
            l.v7 = (l.v7 as i64).wrapping_sub(24_i64);
            l.v6 = l.v9;
            return Some(if ((l.v14 as i64) == 1_i64) { 17 } else { 29 });
        }
        29 => {
            l.a1 = l.v51;
            return Some(if ((l.v14 as i64) != 0_i64) { 30 } else { 32 });
        }
        30 => {
            return Some(19);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v15 = (32_i64.wrapping_mul(l.v8));
            return Some(if (((l.v45.wrapping_add(l.v15)) != 4_i64) || ((l.v53 as i64) >= (l.v15.wrapping_add((l.v45.wrapping_add(24_i64)))))) { 33 } else { 36 });
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = (l.a1, -1_i64);
            return None;
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v16 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if ((l.v16 == 0_i64) || (({ let _ = ({ l.v17 = l.v16; (l.v17 as i64) }); (({ l.v18 = sub_177ccd0(&[0_i64, 10_i64]); (l.v18 as i64) }) == 0_i64) }) || ((l.v18 != 2_i64) || (((l.v18.wrapping_add(8_i64)) != 0_i64) || ((l.v17 != 4_i64) || (((l.v18.wrapping_add(16_i64)) >= (l.v17.wrapping_add(24_i64))) || ((({ l.v19 = sub_177ccd0(&[0_i64, 13_i64]); (l.v19 as i64) }) == 0_i64) || ((l.v19 != 2_i64) || ((l.v19.wrapping_add(8_i64)) != 0_i64))))))))) { 37 } else { 39 });
        }
        37 => {
            let _ = (l.v51, -1_i64);
            return None;
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v20 = (l.v19.wrapping_add(16_i64));
            return Some(if (l.v20 == 5123_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x57d140 | source=crates/kr-airig/src/lib.rs:170 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57d140_part1(l: &mut Locals57D140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d740 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v46 = 2_i64;
            l.v21 = (1_i64 as i8);
            return Some(41);
        }
        41 => {
            l.v22 = (0_i64 as i8);
            return Some(47);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if (l.v20 != 5125_i64) { 44 } else { 46 });
        }
        44 => {
            l.v46 = 1_i64;
            l.v21 = (0_i64 as i8);
            return Some(41);
        }
        45 => {
            return Some(46);
        }
        46 => {
            l.v46 = 4_i64;
            l.v21 = (1_i64 as i8);
            l.v22 = (1_i64 as i8);
            return Some(47);
        }
        47 => {
            l.v23 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if ((l.v23 != 0_i64) && (l.v23 == 2_i64)) { 48 } else { 59 });
        }
        48 => {
            l.v24 = (l.v23.wrapping_add(8_i64));
            return Some(if (l.v24 == 2_i64) { 49 } else { 50 });
        }
        49 => {
            l.v25 = ((l.v23.wrapping_add(16_i64)) as f64);
            return Some(54);
        }
        50 => {
            return Some(if (l.v24 == 1_i64) { 51 } else { 52 });
        }
        51 => {
            l.v25 = ((l.v23.wrapping_add(16_i64)) as f64);
            return Some(53);
        }
        52 => {
            l.v27 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v23.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v25 = (((_mm_unpackhi_pd(&[(l.v27 as i64), (l.v27 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v27 as i64).wrapping_add(0_i64)))) as f64);
            return Some(53);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.v28 = 0_i64;
            return Some(if ((l.v25 as i64) >= ((0.0_f64).to_bits() as i64)) { 55 } else { 56 });
        }
        55 => {
            l.v28 = (l.v25 as i64);
            return Some(56);
        }
        56 => {
            l.v26 = -1_i64;
            return Some(if ((l.v25 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 57 } else { 58 });
        }
        57 => {
            l.v26 = l.v28;
            return Some(58);
        }
        58 => {
            return Some(60);
        }
        59 => {
            l.v26 = 0_i64;
            return Some(60);
        }
        60 => {
            l.v29 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if ((l.v29 != 0_i64) && (l.v29 == 2_i64)) { 61 } else { 72 });
        }
        61 => {
            l.v30 = (l.v29.wrapping_add(8_i64));
            return Some(if (l.v30 == 2_i64) { 62 } else { 63 });
        }
        62 => {
            l.v31 = ((l.v29.wrapping_add(16_i64)) as f64);
            return Some(67);
        }
        63 => {
            return Some(if (l.v30 == 1_i64) { 64 } else { 65 });
        }
        64 => {
            l.v31 = ((l.v29.wrapping_add(16_i64)) as f64);
            return Some(66);
        }
        65 => {
            l.v33 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v29.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v31 = (((_mm_unpackhi_pd(&[(l.v33 as i64), (l.v33 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v33 as i64).wrapping_add(0_i64)))) as f64);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v34 = 0_i64;
            return Some(if ((l.v31 as i64) >= ((0.0_f64).to_bits() as i64)) { 68 } else { 69 });
        }
        68 => {
            l.v34 = (l.v31 as i64);
            return Some(69);
        }
        69 => {
            l.v32 = -1_i64;
            return Some(if ((l.v31 as i64) <= ((1.844674407370955e19_f64).to_bits() as i64)) { 70 } else { 71 });
        }
        70 => {
            l.v32 = l.v34;
            return Some(71);
        }
        71 => {
            return Some(73);
        }
        72 => {
            l.v32 = 0_i64;
            return Some(73);
        }
        73 => {
            l.v35 = sub_177ccd0(&[0_i64, 5_i64]);
            return Some(if ((l.v35 != 0_i64) && ((l.v35 == 2_i64) && ((l.v35.wrapping_add(8_i64)) == 0_i64))) { 74 } else { 130 });
        }
        74 => {
            l.v36 = (l.v35.wrapping_add(16_i64));
            let _ = sub_57d740(&[(l.v57 as i64), l.v36]);
            return Some(if ((l.v57 as i64) == 1_i64) { 75 } else { 77 });
        }
        75 => {
            let _ = sub_16c973(&[l.v58, l.v59]);
            return Some(76);
        }
        76 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(77);
        }
        77 => {
            l.v37 = l.v59;
            l.v48 = l.v58;
            l.ptr = l.v59;
            l.v50 = 0_i64;
            return Some(if (l.v36 != 0_i64) { 78 } else { 127 });
        }
        78 => {
            l.v38 = (l.v26.wrapping_add(l.v32));
            return Some(if ((l.v21 as i64) != 0_i64) { 79 } else { 110 });
        }
        79 => {
            l.v39 = 0_i64;
            return Some(if ((l.v22 as i64) != 0_i64) { 80 } else { 95 });
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x57d140 | source=crates/kr-airig/src/lib.rs:170 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57d140_part2(l: &mut Locals57D140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(if ((!((if (l.v38 as u64).overflowing_add(l.v46 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64)) && ((l.v38.wrapping_add(l.v46)) <= (l.v52 as i64))) { 82 } else { 94 });
        }
        82 => {
            return Some(if (l.v46 == 4_i64) { 83 } else { 84 });
        }
        83 => {
            l.v40 = (l.a3.wrapping_add(l.v38));
            return Some(88);
        }
        84 => {
            return Some(if (l.v46 == 2_i64) { 85 } else { 86 });
        }
        85 => {
            l.v40 = (l.a3.wrapping_add(l.v38));
            return Some(87);
        }
        86 => {
            l.v40 = (l.a3.wrapping_add(l.v38));
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(if (l.v39 == l.v48) { 89 } else { 90 });
        }
        89 => {
            let _ = sub_177620(&[l.v48]);
            l.v37 = l.ptr;
            return Some(90);
        }
        90 => {
            let _ = ((l.v37.wrapping_add(0_i64)), l.v40);
            l.v50 = l.v39;
            l.v38 = (l.v38 as i64).wrapping_add(l.v46);
            return Some(if (l.v36 == l.v39) { 91 } else { 93 });
        }
        91 => {
            return Some(128);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(81);
        }
        94 => {
            return Some(109);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if ((!((if (l.v38 as u64).overflowing_add(l.v46 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64)) && ((l.v38.wrapping_add(l.v46)) <= (l.v52 as i64))) { 97 } else { 108 });
        }
        97 => {
            return Some(if (l.v46 == 2_i64) { 98 } else { 99 });
        }
        98 => {
            l.v41 = (l.a3.wrapping_add(l.v38));
            return Some(102);
        }
        99 => {
            return Some(if (l.v46 == 4_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = sub_172658(&[2_i64, 2_i64, 0_i64]);
            return Some(101);
        }
        101 => {
            l.v41 = (l.a3.wrapping_add(l.v38));
            return Some(102);
        }
        102 => {
            return Some(if (l.v39 == l.v48) { 103 } else { 104 });
        }
        103 => {
            let _ = sub_177620(&[l.v48]);
            l.v37 = l.ptr;
            return Some(104);
        }
        104 => {
            let _ = ((l.v37.wrapping_add(0_i64)), l.v41);
            l.v50 = l.v39;
            l.v38 = (l.v38 as i64).wrapping_add(l.v46);
            return Some(if (l.v36 == l.v39) { 105 } else { 107 });
        }
        105 => {
            return Some(128);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(96);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(124);
        }
        110 => {
            l.v42 = 0_i64;
            return Some(111);
        }
        111 => {
            return Some(if ((!((if (l.v38 as u64).overflowing_add(l.v46 as u64).1 { 1_i64 } else { 0_i64 }) != 0_i64)) && ((l.v38.wrapping_add(l.v46)) <= (l.v52 as i64))) { 112 } else { 123 });
        }
        112 => {
            return Some(if (l.v46 == 2_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = sub_172658(&[1_i64, 1_i64, 0_i64]);
            return Some(114);
        }
        114 => {
            return Some(if (l.v46 == 4_i64) { 115 } else { 117 });
        }
        115 => {
            return Some(76);
        }
        116 => {
            return Some(117);
        }
        117 => {
            l.v43 = (l.a3.wrapping_add(l.v38));
            return Some(if (l.v42 == l.v48) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_177620(&[l.v48]);
            l.v37 = l.ptr;
            return Some(119);
        }
        119 => {
            let _ = ((l.v37.wrapping_add(0_i64)), l.v43);
            l.v50 = l.v42;
            l.v38 = (l.v38 as i64).wrapping_add(l.v46);
            return Some(if (l.v36 == l.v42) { 120 } else { 122 });
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x57d140 | source=crates/kr-airig/src/lib.rs:170 | blocks=120..132
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57d140_part3(l: &mut Locals57D140, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(128);
        }
        121 => {
            return Some(122);
        }
        122 => {
            return Some(111);
        }
        123 => {
            return Some(124);
        }
        124 => {
            let _ = (l.v51, -1_i64);
            return Some(if (l.v48 != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = free(&[l.ptr]);
            return Some(126);
        }
        126 => {
            return Some(129);
        }
        127 => {
            return Some(128);
        }
        128 => {
            l.v44 = l.v51;
            let _ = ((l.v51.wrapping_add(2_i64)), l.v50);
            let _ = (l.v44, l.v48);
            let _ = ((l.v44.wrapping_add(1_i64)), l.ptr);
            return Some(129);
        }
        129 => {
            return Some(131);
        }
        130 => {
            let _ = (l.v51, -1_i64);
            return Some(131);
        }
        131 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x57d140 | size=1531B | source=crates/kr-airig/src/lib.rs:170
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:170 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57d140(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: i64) {
    let mut l = Locals57D140 {
        a1,
        a2,
        a3,
        a4,
        a5,
        ptr: 0_i64,
        v10: 0_u64,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_i32,
        v14: 0_i8,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0.0_f64,
        v26: 0_i64,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0.0_f64,
        v32: 0_i64,
        v33: 0_i128,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v48: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_u64,
        v53: 0_u64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i32,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v7: 0_i64,
        v8: 0_i64,
        v9: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_57d140_part0(&mut l, _pc),
            1 => sub_57d140_part1(&mut l, _pc),
            2 => sub_57d140_part2(&mut l, _pc),
            3 => sub_57d140_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// split-locals | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=297 | chunks=8
#[allow(dead_code)]
struct Locals57A610 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: f64,
    v10: i32,
    v11: u64,
    v12: i64,
    v13: u64,
    v14: u64,
    v15: i64,
    v16: u64,
    v17: u64,
    v18: u64,
    v19: u64,
    v20: u64,
    v21: u64,
    v22: u64,
    v23: f64,
    v24: u64,
    v25: f64,
    v26: f64,
    v27: f64,
    v28: u64,
    v29: f64,
    v30: u64,
    v31: f64,
    v32: u64,
    v33: f64,
    v34: u64,
    v35: f64,
    v36: u64,
    v37: u64,
    v38: f64,
    v39: f64,
    v40: f64,
    v41: f64,
    v42: f64,
    v43: f64,
    v44: f64,
    v45: f64,
    v46: f64,
    v47: f64,
    v48: i128,
    v49: i128,
    v50: i128,
    v51: i128,
    v52: i128,
    v53: u64,
    v54: f64,
    v55: f64,
    v56: u64,
    v57: f64,
    v58: f64,
    v59: f64,
    v6: f64,
    v60: f64,
    v61: f64,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: f64,
    v66: f64,
    v67: f64,
    v8: i64,
    v9: i64,
    _ret: i8,
}

// split-helper 1/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part0(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        0 => {
            l.v6 = ((l.a4 as i64) as f64);
            l.v8 = (l.a1.wrapping_add(64_i64));
            l.v9 = (l.a1.wrapping_add(72_i64));
            return Some(if (l.v8 == 11_i64) { 1 } else { 5 });
        }
        1 => {
            l.v10 = (bcmp(&[(l.a1.wrapping_add(56_i64)), 0_i64, 11_i64]) as i32);
            l.v6 = ((l.a4 as i64) as f64);
            l.v11 = (0_i64 as u64);
            l.v12 = (3_i64.wrapping_mul(l.v9));
            return Some(if ((l.v10 as i64) != 0_i64) { 2 } else { 3 });
        }
        2 => {
            l.v12 = l.v9;
            return Some(4);
        }
        3 => {
            l.v11 = (l.v9 as u64);
            return Some(4);
        }
        4 => {
            return Some(6);
        }
        5 => {
            l.v11 = (0_i64 as u64);
            l.v12 = (l.a1.wrapping_add(72_i64));
            return Some(6);
        }
        6 => {
            l.v13 = ((l.a1.wrapping_add(16_i64)) as u64);
            l.v14 = (((l.v13 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v13 as i64) == 0_i64) { 7 } else { 8 });
        }
        7 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(8);
        }
        8 => {
            l.v15 = (l.a1.wrapping_add(8_i64));
            l.v16 = ((((((l.v16 as i64) >> 8) << 8) | (((if (l.v15 >= (l.v6 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u64);
            return Some(if (((l.v16 as i64) | (if ((l.v13 as i64) == 1_i64) { 1_i64 } else { 0_i64 })) != 1_i64) { 9 } else { 260 });
        }
        9 => {
            return Some(if ((l.v6 as i64) >= (l.v15.wrapping_add((l.v14 as i64)))) { 10 } else { 40 });
        }
        10 => {
            return Some(if (l.v9 == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            l.v19 = (((l.v11 as i64).wrapping_add((l.v12.wrapping_mul((l.v14 as i64))))) as u64);
            l.v16 = ((l.a1.wrapping_add(32_i64)) as u64);
            l.v20 = ((l.a1.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v19 as i64) >= (l.v20 as i64)) { 14 } else { 18 });
        }
        14 => {
            let _ = (l.a2, 9221120237041090560_i64);
            return Some(if (l.v9 == 1_i64) { 15 } else { 17 });
        }
        15 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(22);
        }
        18 => {
            let _ = (l.a2, ((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v19 as i64))))));
            return Some(if (l.v9 == 1_i64) { 19 } else { 21 });
        }
        19 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        20 => {
            return Some(21);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if (((l.v19 as i64).wrapping_add(1_i64)) >= (l.v20 as i64)) { 23 } else { 27 });
        }
        23 => {
            let _ = ((l.a2.wrapping_add(8_i64)), 9221120237041090560_i64);
            return Some(if (l.v9 == 2_i64) { 24 } else { 26 });
        }
        24 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(31);
        }
        27 => {
            let _ = ((l.a2.wrapping_add(8_i64)), ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v19 as i64))).wrapping_add(4_i64)))));
            return Some(if (l.v9 == 2_i64) { 28 } else { 30 });
        }
        28 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if (((l.v19 as i64).wrapping_add(2_i64)) >= (l.v20 as i64)) { 32 } else { 33 });
        }
        32 => {
            l.v59 = (0_i64 as f64);
            return Some(34);
        }
        33 => {
            l.v59 = (((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v19 as i64))).wrapping_add(8_i64)))) as f64);
            return Some(34);
        }
        34 => {
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v59 as i64));
            return Some(if (l.v9 != 3_i64) { 35 } else { 38 });
        }
        35 => {
            l.v61 = ((if (((l.v19 as i64).wrapping_add(3_i64)) >= (l.v20 as i64)) { 0_i64 } else { ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v19 as i64))).wrapping_add(12_i64)))) }) as f64);
            return Some(if ((l.a3 == 3_i64) || ({ let _ = ({ let _ = (l.a2.wrapping_add(24_i64)); (l.v61 as i64) }); (l.v9 != 4_i64) })) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_172658(&[l.a3, l.a3, 0_i64]);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part1(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(if ((l.v13 as i64) < 3_i64) { 41 } else { 42 });
        }
        41 => {
            l.v14 = (1_i64 as u64);
            l.v16 = (0_i64 as u64);
            return Some(50);
        }
        42 => {
            l.v16 = (0_i64 as u64);
            return Some(43);
        }
        43 => {
            l.v18 = ((((l.v14 as i64).wrapping_add((l.v16 as i64))).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v18 as i64) >= (l.v13 as i64)) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_172658(&[({ let _ = (((l.v14 as i64).wrapping_add((l.v16 as i64))).wrapping_shr((1_i64 as u32))); ({ let _ = (l.v13 as i64); 0_i64 }) })]);
            return Some(45);
        }
        45 => {
            return Some(if ((l.v6 as i64) >= (l.v15.wrapping_add((l.v18 as i64)))) { 46 } else { 47 });
        }
        46 => {
            l.v16 = ((((l.v14 as i64).wrapping_add((l.v16 as i64))).wrapping_shr((1_i64 as u32))) as u64);
            return Some(48);
        }
        47 => {
            l.v14 = ((((l.v14 as i64).wrapping_add((l.v16 as i64))).wrapping_shr((1_i64 as u32))) as u64);
            return Some(48);
        }
        48 => {
            return Some(if (((l.v14 as i64).wrapping_sub((l.v16 as i64))) > 1_i64) { 43 } else { 49 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v21 = (((l.v11 as i64).wrapping_add((l.v12.wrapping_mul((l.v16 as i64))))) as u64);
            return Some(if ((l.v8 == 4_i64) && ((l.a1.wrapping_add(56_i64)) == 1346720851_i64)) { 51 } else { 63 });
        }
        51 => {
            return Some(if (l.v9 != 0_i64) { 52 } else { 61 });
        }
        52 => {
            l.v16 = ((l.a1.wrapping_add(32_i64)) as u64);
            l.v56 = ((l.a1.wrapping_add(40_i64)) as u64);
            l.v57 = ((if ((l.v21 as i64) >= (l.v56 as i64)) { 0_i64 } else { ((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v21 as i64))))) }) as f64);
            let _ = (l.a2, (l.v57 as i64));
            return Some(if (l.v9 != 1_i64) { 53 } else { 60 });
        }
        53 => {
            l.v63 = ((if (((l.v21 as i64).wrapping_add(1_i64)) >= (l.v56 as i64)) { 0_i64 } else { ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(4_i64)))) }) as f64);
            let _ = ((l.a2.wrapping_add(8_i64)), (l.v63 as i64));
            return Some(if (l.v9 != 2_i64) { 54 } else { 59 });
        }
        54 => {
            l.v66 = ((if (((l.v21 as i64).wrapping_add(2_i64)) >= (l.v56 as i64)) { 0_i64 } else { ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(8_i64)))) }) as f64);
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v66 as i64));
            return Some(if (l.v9 != 3_i64) { 55 } else { 58 });
        }
        55 => {
            l.v67 = ((if (((l.v21 as i64).wrapping_add(3_i64)) >= (l.v56 as i64)) { 0_i64 } else { ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(12_i64)))) }) as f64);
            return Some(if ((l.a3 == 3_i64) || ({ let _ = ({ let _ = (l.a2.wrapping_add(24_i64)); (l.v67 as i64) }); (l.v9 != 4_i64) })) { 56 } else { 57 });
        }
        56 => {
            let _ = sub_172658(&[l.a3, l.a3, 0_i64]);
            return Some(57);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        62 => {
            return Some(63);
        }
        63 => {
            return Some(if ((l.v16 as i64) >= (l.v13 as i64)) { 64 } else { 65 });
        }
        64 => {
            let _ = sub_172658(&[(l.v16 as i64), (l.v13 as i64), 0_i64]);
            return Some(65);
        }
        65 => {
            return Some(if ((l.v14 as i64) >= (l.v13 as i64)) { 66 } else { 67 });
        }
        66 => {
            let _ = sub_172658(&[(l.v14 as i64), (l.v13 as i64), 0_i64]);
            return Some(67);
        }
        67 => {
            return Some(if (l.v9 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v22 = (((l.v11 as i64).wrapping_add(((l.v14 as i64).wrapping_mul(l.v12)))) as u64);
            l.v23 = (({ let _d = ((l.v15.wrapping_add((l.v14 as i64))).wrapping_sub((l.v15.wrapping_add((l.v16 as i64))))); if _d == 0 { 0_i64 } else { ((l.v6 as i64).wrapping_sub((l.v15.wrapping_add((l.v16 as i64))))).wrapping_div(_d) } }) as f64);
            return Some(if (l.v9 == 4_i64) { 71 } else { 190 });
        }
        71 => {
            l.v16 = ((l.a1.wrapping_add(32_i64)) as u64);
            l.v24 = ((l.a1.wrapping_add(40_i64)) as u64);
            l.v25 = (0_i64 as f64);
            l.v26 = (0_i64 as f64);
            return Some(if ((l.v21 as i64) < (l.v24 as i64)) { 72 } else { 80 });
        }
        72 => {
            l.v26 = (((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v21 as i64))))) as f64);
            l.v27 = (0_i64 as f64);
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 73 } else { 79 });
        }
        73 => {
            return Some(74);
        }
        74 => {
            l.v28 = (((l.v21 as i64).wrapping_add(1_i64)) as u64);
            l.v29 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(1_i64)) >= (l.v24 as i64)) { 75 } else { 77 });
        }
        75 => {
            return Some(86);
        }
        76 => {
            return Some(77);
        }
        77 => {
            return Some(92);
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(84);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part2(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    match pc {
        80 => {
            l.v27 = (0_i64 as f64);
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 81 } else { 83 });
        }
        81 => {
            return Some(74);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v27 = (((l.v26 as i64).wrapping_mul(((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v22 as i64))))))) as f64);
            l.v28 = (((l.v21 as i64).wrapping_add(1_i64)) as u64);
            l.v29 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(1_i64)) >= (l.v24 as i64)) { 85 } else { 91 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v30 = (((l.v22 as i64).wrapping_add(1_i64)) as u64);
            l.v31 = (0_i64 as f64);
            return Some(if (((l.v22 as i64).wrapping_add(1_i64)) >= (l.v24 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(94);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(100);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v29 = (((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(4_i64)))) as f64);
            l.v30 = (((l.v22 as i64).wrapping_add(1_i64)) as u64);
            l.v31 = (0_i64 as f64);
            return Some(if (((l.v22 as i64).wrapping_add(1_i64)) >= (l.v24 as i64)) { 93 } else { 99 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v32 = (((l.v21 as i64).wrapping_add(2_i64)) as u64);
            l.v33 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(2_i64)) >= (l.v24 as i64)) { 95 } else { 97 });
        }
        95 => {
            return Some(102);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(108);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.v31 = (((l.v27 as i64).wrapping_add(((l.v29 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(4_i64)))))))) as f64);
            l.v32 = (((l.v21 as i64).wrapping_add(2_i64)) as u64);
            l.v33 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(2_i64)) >= (l.v24 as i64)) { 101 } else { 107 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v34 = (((l.v22 as i64).wrapping_add(2_i64)) as u64);
            l.v35 = (0_i64 as f64);
            return Some(if (((l.v22 as i64).wrapping_add(2_i64)) >= (l.v24 as i64)) { 103 } else { 105 });
        }
        103 => {
            return Some(110);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(116);
        }
        106 => {
            return Some(107);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v33 = (((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(8_i64)))) as f64);
            l.v34 = (((l.v22 as i64).wrapping_add(2_i64)) as u64);
            l.v35 = (0_i64 as f64);
            return Some(if (((l.v22 as i64).wrapping_add(2_i64)) >= (l.v24 as i64)) { 109 } else { 115 });
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v36 = (((l.v21 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v21 as i64).wrapping_add(3_i64)) >= (l.v24 as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(118);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(188);
        }
        114 => {
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v35 = (((l.v31 as i64).wrapping_add(((l.v33 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))))))) as f64);
            l.v36 = (((l.v21 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v21 as i64).wrapping_add(3_i64)) >= (l.v24 as i64)) { 117 } else { 187 });
        }
        117 => {
            return Some(118);
        }
        118 => {
            l.v37 = (((l.v22 as i64).wrapping_add(3_i64)) as u64);
            l.v38 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v22 as i64).wrapping_add(3_i64)) < (l.v24 as i64)) { 119 } else { 120 });
        }
        119 => {
            l.v38 = ((0_i64.wrapping_add((if (((l.v35 as i64).wrapping_add(((l.v25 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(12_i64)))))))) < ((0.0_f64).to_bits() as i64)) { 1_i64 } else { 0_i64 }))) as f64);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part3(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    match pc {
        120 => {
            l.v39 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v23 as i64))) as f64);
            l.v40 = (0_i64 as f64);
            l.v41 = (0_i64 as f64);
            return Some(if ((l.v21 as i64) < (l.v24 as i64)) { 121 } else { 129 });
        }
        121 => {
            l.v41 = ((((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v21 as i64))))).wrapping_mul((l.v39 as i64))) as f64);
            l.v42 = (0_i64 as f64);
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 122 } else { 128 });
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = (l.a2, 9221120237041090560_i64);
            l.v43 = (0_i64 as f64);
            return Some(if ((l.v28 as i64) >= (l.v24 as i64)) { 124 } else { 126 });
        }
        124 => {
            return Some(135);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(141);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(133);
        }
        129 => {
            l.v42 = (0_i64 as f64);
            return Some(if ((l.v22 as i64) >= (l.v24 as i64)) { 130 } else { 132 });
        }
        130 => {
            return Some(123);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v42 = (((l.v41 as i64).wrapping_add((((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v22 as i64))))).wrapping_mul(((l.v38 as i64).wrapping_mul((l.v23 as i64))))))) as f64);
            let _ = (l.a2, (l.v42 as i64));
            l.v43 = (0_i64 as f64);
            return Some(if ((l.v28 as i64) >= (l.v24 as i64)) { 134 } else { 140 });
        }
        134 => {
            return Some(135);
        }
        135 => {
            l.v44 = (0_i64 as f64);
            return Some(if ((l.v30 as i64) >= (l.v24 as i64)) { 136 } else { 138 });
        }
        136 => {
            return Some(143);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(149);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v43 = ((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(4_i64)))).wrapping_mul((l.v39 as i64))) as f64);
            l.v44 = (0_i64 as f64);
            return Some(if ((l.v30 as i64) >= (l.v24 as i64)) { 142 } else { 148 });
        }
        142 => {
            return Some(143);
        }
        143 => {
            let _ = ((l.a2.wrapping_add(8_i64)), 9221120237041090560_i64);
            l.v45 = (0_i64 as f64);
            return Some(if ((l.v32 as i64) >= (l.v24 as i64)) { 144 } else { 146 });
        }
        144 => {
            return Some(151);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(157);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(149);
        }
        149 => {
            l.v44 = (((l.v43 as i64).wrapping_add((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(4_i64)))).wrapping_mul(((l.v38 as i64).wrapping_mul((l.v23 as i64))))))) as f64);
            let _ = ((l.a2.wrapping_add(8_i64)), (l.v44 as i64));
            l.v45 = (0_i64 as f64);
            return Some(if ((l.v32 as i64) >= (l.v24 as i64)) { 150 } else { 156 });
        }
        150 => {
            return Some(151);
        }
        151 => {
            l.v46 = (0_i64 as f64);
            return Some(if ((l.v34 as i64) >= (l.v24 as i64)) { 152 } else { 154 });
        }
        152 => {
            return Some(159);
        }
        153 => {
            return Some(154);
        }
        154 => {
            return Some(165);
        }
        155 => {
            return Some(156);
        }
        156 => {
            return Some(157);
        }
        157 => {
            l.v45 = ((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(8_i64)))).wrapping_mul((l.v39 as i64))) as f64);
            l.v46 = (0_i64 as f64);
            return Some(if ((l.v34 as i64) >= (l.v24 as i64)) { 158 } else { 164 });
        }
        158 => {
            return Some(159);
        }
        159 => {
            let _ = ((l.a2.wrapping_add(16_i64)), 9221120237041090560_i64);
            l.v47 = (0_i64 as f64);
            return Some(if ((l.v36 as i64) >= (l.v24 as i64)) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part4(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_div_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sqrt = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { f64::from_bits(x as u64).sqrt().to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        160 => {
            return Some(167);
        }
        161 => {
            return Some(162);
        }
        162 => {
            return Some(173);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(165);
        }
        165 => {
            l.v46 = (((l.v45 as i64).wrapping_add((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))).wrapping_mul(((l.v38 as i64).wrapping_mul((l.v23 as i64))))))) as f64);
            let _ = ((l.a2.wrapping_add(16_i64)), (l.v46 as i64));
            l.v47 = (0_i64 as f64);
            return Some(if ((l.v36 as i64) >= (l.v24 as i64)) { 166 } else { 172 });
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(if ((l.v37 as i64) >= (l.v24 as i64)) { 168 } else { 170 });
        }
        168 => {
            return Some(175);
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(182);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v47 = (((l.v39 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(12_i64)))))) as f64);
            return Some(if ((l.v37 as i64) >= (l.v24 as i64)) { 174 } else { 181 });
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(if (l.a3 != 3_i64) { 176 } else { 179 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = ((l.a2.wrapping_add(24_i64)), (l.v40 as i64));
            let _ = (((l.v48 as i64).wrapping_add(0_i64)), (((l.v40 as i64).wrapping_mul((l.v40 as i64))).wrapping_add((((l.v46 as i64).wrapping_mul((l.v46 as i64))).wrapping_add((((l.v44 as i64).wrapping_mul((l.v44 as i64))).wrapping_add(((l.v42 as i64).wrapping_mul((l.v42 as i64))))))))));
            l.v49 = (0_i64 as i128);
            let _ = (((l.v49 as i64).wrapping_add(0_i64)), sqrt(&[((l.v48 as i64).wrapping_add(0_i64))]));
            l.v50 = (_mm_cmpeq_sd(&[0_i64, (l.v48 as i64)]) as i128);
            l.v51 = (_mm_or_pd(&[_mm_and_pd(&[0_i64, (l.v50 as i64)]), _mm_andn_pd(&[(l.v50 as i64), (l.v49 as i64)])]) as i128);
            l.v52 = (_mm_unpacklo_pd(&[(l.v51 as i64), (l.v51 as i64)]) as i128);
            let _ = (l.a2, _mm_div_pd(&[l.a2, (l.v52 as i64)]));
            let _ = ((l.a2.wrapping_add(16_i64)), _mm_div_pd(&[(l.a2.wrapping_add(16_i64)), (l.v52 as i64)]));
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            let _ = sub_172658(&[3_i64, 3_i64, 0_i64]);
            return Some(181);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v40 = (((l.v47 as i64).wrapping_add(((l.v23 as i64).wrapping_mul(((l.v38 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(12_i64)))))))))) as f64);
            return Some(if (l.a3 != 3_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(177);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(180);
        }
        186 => {
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v25 = (((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(12_i64)))) as f64);
            return Some(118);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v16 = ((l.a1.wrapping_add(32_i64)) as u64);
            l.v53 = ((l.a1.wrapping_add(40_i64)) as u64);
            l.v54 = ((((1.0_f64).to_bits() as i64).wrapping_sub((l.v23 as i64))) as f64);
            l.v55 = (0_i64 as f64);
            return Some(if ((l.v21 as i64) < (l.v53 as i64)) { 191 } else { 251 });
        }
        191 => {
            l.v55 = ((((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v21 as i64))))).wrapping_mul((l.v54 as i64))) as f64);
            return Some(if ((l.v22 as i64) >= (l.v53 as i64)) { 192 } else { 250 });
        }
        192 => {
            return Some(193);
        }
        193 => {
            let _ = (l.a2, 9221120237041090560_i64);
            return Some(if (l.v9 == 1_i64) { 194 } else { 196 });
        }
        194 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v60 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(1_i64)) < (l.v53 as i64)) { 198 } else { 241 });
        }
        198 => {
            l.v60 = ((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(4_i64)))).wrapping_mul((l.v54 as i64))) as f64);
            return Some(if (((l.v22 as i64).wrapping_add(1_i64)) >= (l.v53 as i64)) { 199 } else { 240 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part5(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        200 => {
            let _ = ((l.a2.wrapping_add(8_i64)), 9221120237041090560_i64);
            return Some(if (l.v9 == 2_i64) { 201 } else { 203 });
        }
        201 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v62 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(2_i64)) < (l.v53 as i64)) { 205 } else { 231 });
        }
        205 => {
            l.v62 = ((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(8_i64)))).wrapping_mul((l.v54 as i64))) as f64);
            return Some(if (((l.v22 as i64).wrapping_add(2_i64)) >= (l.v53 as i64)) { 206 } else { 230 });
        }
        206 => {
            return Some(207);
        }
        207 => {
            let _ = ((l.a2.wrapping_add(16_i64)), 9221120237041090560_i64);
            return Some(if (l.v9 == 3_i64) { 208 } else { 210 });
        }
        208 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v64 = (0_i64 as f64);
            l.v65 = (0_i64 as f64);
            return Some(if (((l.v21 as i64).wrapping_add(3_i64)) < (l.v53 as i64)) { 212 } else { 221 });
        }
        212 => {
            l.v65 = (((l.v54 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v21 as i64))).wrapping_add(12_i64)))))) as f64);
            return Some(if (((l.v22 as i64).wrapping_add(3_i64)) >= (l.v53 as i64)) { 213 } else { 220 });
        }
        213 => {
            return Some(214);
        }
        214 => {
            return Some(if (l.a3 == 3_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(216);
        }
        216 => {
            let _ = sub_172658(&[l.a3, l.a3, 0_i64]);
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = ((l.a2.wrapping_add(24_i64)), (l.v64 as i64));
            return Some(216);
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(225);
        }
        221 => {
            return Some(if (((l.v22 as i64).wrapping_add(3_i64)) >= (l.v53 as i64)) { 222 } else { 224 });
        }
        222 => {
            return Some(214);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            l.v64 = (((l.v65 as i64).wrapping_add(((l.v23 as i64).wrapping_mul(((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(12_i64)))))))) as f64);
            return Some(if (l.a3 == 3_i64) { 226 } else { 228 });
        }
        226 => {
            return Some(216);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(218);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(235);
        }
        231 => {
            return Some(if (((l.v22 as i64).wrapping_add(2_i64)) >= (l.v53 as i64)) { 232 } else { 234 });
        }
        232 => {
            return Some(207);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = ((l.a2.wrapping_add(16_i64)), ((l.v62 as i64).wrapping_add((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(8_i64)))).wrapping_mul((l.v23 as i64))))));
            return Some(if (l.v9 == 3_i64) { 236 } else { 238 });
        }
        236 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(211);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part6(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    match pc {
        240 => {
            return Some(245);
        }
        241 => {
            return Some(if (((l.v22 as i64).wrapping_add(1_i64)) >= (l.v53 as i64)) { 242 } else { 244 });
        }
        242 => {
            return Some(200);
        }
        243 => {
            return Some(244);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = ((l.a2.wrapping_add(8_i64)), ((l.v60 as i64).wrapping_add((((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v22 as i64))).wrapping_add(4_i64)))).wrapping_mul((l.v23 as i64))))));
            return Some(if (l.v9 == 2_i64) { 246 } else { 248 });
        }
        246 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(204);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(255);
        }
        251 => {
            return Some(if ((l.v22 as i64) >= (l.v53 as i64)) { 252 } else { 254 });
        }
        252 => {
            return Some(193);
        }
        253 => {
            return Some(254);
        }
        254 => {
            return Some(255);
        }
        255 => {
            let _ = (l.a2, ((l.v55 as i64).wrapping_add((((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v22 as i64))))).wrapping_mul((l.v23 as i64))))));
            return Some(if (l.v9 == 1_i64) { 256 } else { 258 });
        }
        256 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(197);
        }
        259 => {
            return Some(260);
        }
        260 => {
            return Some(if (l.v9 == 0_i64) { 261 } else { 263 });
        }
        261 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v16 = ((l.a1.wrapping_add(32_i64)) as u64);
            l.v17 = ((l.a1.wrapping_add(40_i64)) as u64);
            return Some(if ((l.v11 as i64) >= (l.v17 as i64)) { 264 } else { 268 });
        }
        264 => {
            let _ = (l.a2, 9221120237041090560_i64);
            return Some(if (l.v9 == 1_i64) { 265 } else { 267 });
        }
        265 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(272);
        }
        268 => {
            let _ = (l.a2, ((l.v16 as i64).wrapping_add((4_i64.wrapping_mul((l.v11 as i64))))));
            return Some(if (l.v9 == 1_i64) { 269 } else { 271 });
        }
        269 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        270 => {
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(if (((l.v11 as i64).wrapping_add(1_i64)) >= (l.v17 as i64)) { 273 } else { 277 });
        }
        273 => {
            let _ = ((l.a2.wrapping_add(8_i64)), 9221120237041090560_i64);
            return Some(if (l.v9 == 2_i64) { 274 } else { 276 });
        }
        274 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(281);
        }
        277 => {
            let _ = ((l.a2.wrapping_add(8_i64)), ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v11 as i64))).wrapping_add(4_i64)))));
            return Some(if (l.v9 == 2_i64) { 278 } else { 280 });
        }
        278 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x57a610 | source=crates/kr-airig/src/lib.rs:338 | blocks=280..297
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57a610_part7(l: &mut Locals57A610, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        280 => {
            return Some(281);
        }
        281 => {
            return Some(if (((l.v11 as i64).wrapping_add(2_i64)) >= (l.v17 as i64)) { 282 } else { 286 });
        }
        282 => {
            let _ = ((l.a2.wrapping_add(16_i64)), 9221120237041090560_i64);
            return Some(if (l.v9 == 3_i64) { 283 } else { 285 });
        }
        283 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        284 => {
            return Some(285);
        }
        285 => {
            return Some(290);
        }
        286 => {
            let _ = ((l.a2.wrapping_add(16_i64)), ((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v11 as i64))).wrapping_add(8_i64)))));
            return Some(if (l.v9 == 3_i64) { 287 } else { 289 });
        }
        287 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(290);
        }
        290 => {
            return Some(if (((l.v11 as i64).wrapping_add(3_i64)) >= (l.v17 as i64)) { 291 } else { 292 });
        }
        291 => {
            l.v58 = (0_i64 as f64);
            return Some(293);
        }
        292 => {
            l.v58 = (((l.v16 as i64).wrapping_add(((4_i64.wrapping_mul((l.v11 as i64))).wrapping_add(12_i64)))) as f64);
            return Some(293);
        }
        293 => {
            return Some(if ((l.a3 == 3_i64) || ({ let _ = ({ let _ = (l.a2.wrapping_add(24_i64)); (l.v58 as i64) }); (l.v9 != 4_i64) })) { 294 } else { 295 });
        }
        294 => {
            let _ = sub_172658(&[l.a3, l.a3, 0_i64]);
            return Some(295);
        }
        295 => {
            l._ret = ((l.v16 as i64) as i8);
            return None;
        }
        296 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x57a610 | size=2625B | source=crates/kr-airig/src/lib.rs:338
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:301 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57a610(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: f64) -> i8 {
    let mut l = Locals57A610 {
        a1,
        a2,
        a3,
        a4,
        v10: 0_i32,
        v11: 0_u64,
        v12: 0_i64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_u64,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u64,
        v20: 0_u64,
        v21: 0_u64,
        v22: 0_u64,
        v23: 0.0_f64,
        v24: 0_u64,
        v25: 0.0_f64,
        v26: 0.0_f64,
        v27: 0.0_f64,
        v28: 0_u64,
        v29: 0.0_f64,
        v30: 0_u64,
        v31: 0.0_f64,
        v32: 0_u64,
        v33: 0.0_f64,
        v34: 0_u64,
        v35: 0.0_f64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0.0_f64,
        v39: 0.0_f64,
        v40: 0.0_f64,
        v41: 0.0_f64,
        v42: 0.0_f64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0.0_f64,
        v46: 0.0_f64,
        v47: 0.0_f64,
        v48: 0_i128,
        v49: 0_i128,
        v50: 0_i128,
        v51: 0_i128,
        v52: 0_i128,
        v53: 0_u64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0_u64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v6: 0.0_f64,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v8: 0_i64,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_57a610_part0(&mut l, _pc),
            1 => sub_57a610_part1(&mut l, _pc),
            2 => sub_57a610_part2(&mut l, _pc),
            3 => sub_57a610_part3(&mut l, _pc),
            4 => sub_57a610_part4(&mut l, _pc),
            5 => sub_57a610_part5(&mut l, _pc),
            6 => sub_57a610_part6(&mut l, _pc),
            7 => sub_57a610_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x57bc40 | source=crates/kr-airig/src/lib.rs:424 | blocks=80 | chunks=2
#[allow(dead_code)]
struct Locals57BC40 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: f64,
    i: i64,
    ptr: i64,
    ptra: i64,
    v10: i64,
    v11: i128,
    v12: i128,
    v13: i128,
    v14: u64,
    v15: i64,
    v16: i64,
    v17: u64,
    v19: i64,
    v20: i64,
    v21: i128,
    v22: i128,
    v24: u64,
    v25: i128,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i128,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i64,
    v41: i64,
    v42: i128,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: f64,
    v48: f64,
    v49: f64,
    v50: f64,
    v51: f64,
    v52: f64,
    v53: f64,
    v54: f64,
    v55: f64,
    v56: f64,
    v57: f64,
    v58: f64,
    v59: f64,
    v60: f64,
    v61: f64,
    v62: f64,
    v63: f64,
    v64: f64,
    v65: f64,
    v66: f64,
    v67: f64,
    v68: f64,
    v69: i128,
    v7: u64,
    v70: i64,
    v71: i128,
    v72: i128,
    v73: i128,
    v74: i128,
    v75: i128,
    v76: i128,
    v80: i64,
    v81: i128,
    v82: i128,
    v83: i128,
    v84: i128,
    v85: i128,
    v86: i64,
    v87: i64,
    v88: i64,
}

// split-helper 1/2 | addr=0x57bc40 | source=crates/kr-airig/src/lib.rs:424 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57bc40_part0(l: &mut Locals57BC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_57bc40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v7 = ((l.a5.wrapping_add(16_i64)) as u64);
            return Some(if (l.a2 >= (l.v7 as i64)) { 1 } else { 3 });
        }
        1 => {
            return Some(2);
        }
        2 => {
            let _ = sub_172658(&[l.a2, (l.v7 as i64), 0_i64]);
            return Some(3);
        }
        3 => {
            l.v10 = ((l.a5.wrapping_add(8_i64)).wrapping_add((136_i64.wrapping_mul(l.a2))));
            return Some(if (l.v10 != 0_i64) { 4 } else { 6 });
        }
        4 => {
            let _ = ((l.a1.wrapping_add(112_i64)), (l.v10.wrapping_add(120_i64)));
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v10.wrapping_add(104_i64)));
            let _ = ((l.a1.wrapping_add(80_i64)), (l.v10.wrapping_add(88_i64)));
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v10.wrapping_add(72_i64)));
            l.v11 = ((l.v10.wrapping_add(8_i64)) as i128);
            l.v12 = ((l.v10.wrapping_add(24_i64)) as i128);
            l.v13 = ((l.v10.wrapping_add(40_i64)) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v10.wrapping_add(56_i64)));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v13 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v12 as i64));
            let _ = (l.a1, (l.v11 as i64));
            return None;
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v14 = ((l.a3.wrapping_add(16_i64)) as u64);
            return Some(if (l.a2 >= (l.v14 as i64)) { 7 } else { 9 });
        }
        7 => {
            return Some(8);
        }
        8 => {
            let _ = sub_172658(&[l.a2, (l.v14 as i64), 0_i64]);
            return Some(9);
        }
        9 => {
            l.v15 = (l.a3.wrapping_add(8_i64));
            l.ptr = (168_i64.wrapping_mul(l.a2));
            l.v16 = (l.v15.wrapping_add(((168_i64.wrapping_mul(l.a2)).wrapping_add(56_i64))));
            return Some(if (l.v16 >= 0_i64) { 10 } else { 11 });
        }
        10 => {
            let _ = sub_57bc40(&[l.v88, (l.v15.wrapping_add(((168_i64.wrapping_mul(l.a2)).wrapping_add(56_i64)))), l.a3, l.a4, l.a5, (l.a6 as i64)]);
            return Some(11);
        }
        11 => {
            l.v80 = l.v16;
            return Some(if ((l.a4 != 0_i64) && ((l.a4.wrapping_add(3_i64)) != 0_i64)) { 12 } else { 39 });
        }
        12 => {
            l.v17 = (sub_5891a0(&[(l.a4.wrapping_add(4_i64)), (l.a4.wrapping_add(5_i64)), l.a2]) as u64);
            l.v19 = l.a4;
            l.v20 = (l.a4.wrapping_add(1_i64));
            l.v21 = (_mm_cvtsi32_si128(&[((l.v17 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v22 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v21 as i64), (l.v21 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(13);
        }
        13 => {
            return Some(if true { 14 } else { 23 });
        }
        14 => {
            l.v24 = ((l.v20 & (l.v17 as i64)) as u64);
            l.v25 = (_mm_loadu_si128(&[(l.v19.wrapping_add((l.v24 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v25 as i64), (l.v22 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 16 } else { 18 });
        }
        15 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(13);
        }
        16 => {
            return Some(23);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v25 as i64), -1_i64])]) != 0_i64) { 20 } else { 22 });
        }
        20 => {
            l.v30 = 0_i64;
            return Some(33);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v17 = ((l.i.wrapping_add(((l.v24 as i64).wrapping_add(16_i64)))) as u64);
            return Some(13);
        }
        23 => {
            return Some(24);
        }
        24 => {
            return Some(if true { 25 } else { 32 });
        }
        25 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v27 = (-248_i64.wrapping_mul((l.v20 & ((l.v24 as i64).wrapping_add(0_i64)))));
            return Some(if (l.a2 == (l.v19.wrapping_add((l.v27.wrapping_sub(248_i64))))) { 26 } else { 28 });
        }
        26 => {
            return Some(32);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(19);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(24);
        }
        32 => {
            l.v30 = (l.v27.wrapping_add(l.v19));
            return Some(33);
        }
        33 => {
            l.v28 = (l.v30.wrapping_sub(240_i64));
            return Some(if (l.v30 == 0_i64) { 34 } else { 35 });
        }
        34 => {
            l.v28 = 0_i64;
            return Some(35);
        }
        35 => {
            l.v29 = malloc(&[24_i64]);
            return Some(if (l.v29 == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(59);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(43);
        }
        39 => {
            l.v28 = 0_i64;
            l.v29 = malloc(&[24_i64]);
            return Some(if (l.v29 == 0_i64) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x57bc40 | source=crates/kr-airig/src/lib.rs:424 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57bc40_part1(l: &mut Locals57BC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_57a610 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57b060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(59);
        }
        41 => {
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.a2 = l.v29;
            l.v31 = (l.ptr.wrapping_add(l.v15));
            let _ = ((l.v29.wrapping_add(2_i64)), (l.v31.wrapping_add(80_i64)));
            let _ = (l.v29, (l.v31.wrapping_add(64_i64)));
            l.v32 = malloc(&[32_i64]);
            return Some(if (l.v32 == 0_i64) { 44 } else { 47 });
        }
        44 => {
            return Some(45);
        }
        45 => {
            let _ = sub_16c973(&[8_i64, 32_i64]);
            return Some(8);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v33 = l.v32;
            l.v34 = (_mm_loadu_si128(&[(l.v31.wrapping_add(88_i64))]) as i128);
            let _ = ((l.v32.wrapping_add(1_i64)), _mm_loadu_si128(&[(l.v31.wrapping_add(104_i64))]));
            let _ = (l.v32, (l.v34 as i64));
            l.v35 = malloc(&[24_i64]);
            return Some(if (l.v35 == 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(59);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v36 = l.v35;
            let _ = ((l.v35.wrapping_add(2_i64)), (l.v31.wrapping_add(136_i64)));
            let _ = (l.v35, (l.v31.wrapping_add(120_i64)));
            return Some(if (l.v28 == 0_i64) { 51 } else { 54 });
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v46 = l.v80;
            return Some(76);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.ptra = l.v35;
            return Some(if (l.v28 != -1_i64) { 55 } else { 61 });
        }
        55 => {
            l.v37 = l.a2;
            l.v81 = (0_i64 as i128);
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_57a610(&[l.v28, (l.v81 as i64), 3_i64, (l.a6 as i64)]);
            l.v38 = malloc(&[24_i64]);
            return Some(if (l.v38 != 0_i64) { 56 } else { 58 });
        }
        56 => {
            l.a2 = l.v38;
            let _ = ((l.v38.wrapping_add(2_i64)), (l.v82 as i64));
            let _ = (l.v38, (l.v81 as i64));
            let _ = free(&[l.v37]);
            l.v36 = l.ptra;
            return Some(62);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            let _ = sub_16c973(&[8_i64, 24_i64]);
            return Some(2);
        }
        60 => {
            return Some(61);
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(if ((l.v28.wrapping_add(10_i64)) == -1_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(69);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v39 = l.a2;
            l.v81 = (0_i64 as i128);
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v82 as i64).wrapping_add(1_i64)), 4607182418800017408_i64);
            let _ = sub_57a610(&[(l.v28.wrapping_add(10_i64)), (l.v81 as i64), 4_i64, (l.a6 as i64)]);
            l.v40 = malloc(&[32_i64]);
            return Some(if (l.v40 == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(45);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v41 = l.v40;
            l.v42 = ((l.v81 as i64) as i128);
            let _ = ((l.v40.wrapping_add(1_i64)), _mm_load_si128(&[(l.v82 as i64)]));
            let _ = (l.v40, (l.v42 as i64));
            let _ = free(&[l.v33]);
            l.v33 = l.v41;
            l.a2 = l.v39;
            l.v36 = l.ptra;
            return Some(69);
        }
        69 => {
            return Some(if ((l.v28.wrapping_add(20_i64)) == -1_i64) { 70 } else { 72 });
        }
        70 => {
            return Some(52);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v43 = l.a2;
            l.v81 = (0_i64 as i128);
            let _ = (((l.v82 as i64).wrapping_add(0_i64)), 4607182418800017408_i64);
            let _ = sub_57a610(&[(l.v28.wrapping_add(20_i64)), (l.v81 as i64), 3_i64, (l.a6 as i64)]);
            l.v44 = malloc(&[24_i64]);
            return Some(if (l.v44 == 0_i64) { 73 } else { 75 });
        }
        73 => {
            return Some(59);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v45 = l.v44;
            let _ = ((l.v44.wrapping_add(2_i64)), (l.v82 as i64));
            let _ = (l.v44, (l.v81 as i64));
            let _ = free(&[l.ptra]);
            l.v36 = l.v45;
            l.v46 = l.v80;
            l.a2 = l.v43;
            return Some(76);
        }
        76 => {
            l.v47 = ((l.v33.wrapping_add(2_i64)) as f64);
            l.v48 = ((l.v33.wrapping_add(3_i64)) as f64);
            l.v49 = ((l.v36.wrapping_add(2_i64)) as f64);
            l.v50 = ((l.v33.wrapping_mul(l.v33)) as f64);
            l.v51 = ((l.v33.wrapping_add(1_i64)) as f64);
            l.v52 = ((l.v33.wrapping_mul((l.v51 as i64))) as f64);
            l.v53 = (((l.v51 as i64).wrapping_mul((l.v51 as i64))) as f64);
            l.v54 = (((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v50 as i64).wrapping_add(((l.v53 as i64).wrapping_add(((l.v50 as i64).wrapping_add((l.v53 as i64))))))))).wrapping_mul((l.v49 as i64))) as f64);
            l.v55 = (((l.v51 as i64).wrapping_mul((l.v47 as i64))) as f64);
            l.v56 = ((l.v33.wrapping_mul((l.v48 as i64))) as f64);
            l.v57 = (((((l.v55 as i64).wrapping_sub((l.v56 as i64))).wrapping_add(((l.v55 as i64).wrapping_sub((l.v56 as i64))))).wrapping_mul((l.v49 as i64))) as f64);
            l.v58 = ((l.v33.wrapping_mul((l.v47 as i64))) as f64);
            l.v59 = (((l.v51 as i64).wrapping_mul((l.v48 as i64))) as f64);
            l.v60 = ((((l.v58 as i64).wrapping_add(((l.v59 as i64).wrapping_add(((l.v58 as i64).wrapping_add((l.v59 as i64))))))).wrapping_mul((l.v49 as i64))) as f64);
            l.v61 = (((l.v56 as i64).wrapping_add((l.v55 as i64))) as f64);
            l.v62 = (((l.v47 as i64).wrapping_mul((l.v47 as i64))) as f64);
            l.v63 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v50 as i64).wrapping_add(((l.v62 as i64).wrapping_add(((l.v50 as i64).wrapping_add((l.v62 as i64))))))))) as f64);
            l.v64 = ((l.v36.wrapping_add(1_i64)) as f64);
            l.v65 = (((l.v47 as i64).wrapping_mul((l.v48 as i64))) as f64);
            l.v66 = (((((l.v52 as i64).wrapping_sub((l.v65 as i64))).wrapping_add(((l.v52 as i64).wrapping_sub((l.v65 as i64))))).wrapping_mul((l.v64 as i64))) as f64);
            l.v67 = (((l.v65 as i64).wrapping_add((l.v52 as i64))) as f64);
            l.v68 = (l.v36 as f64);
            let _ = ((l.v81 as i64), ((((1.0_f64).to_bits() as i64).wrapping_sub(((l.v62 as i64).wrapping_add(((l.v53 as i64).wrapping_add(((l.v62 as i64).wrapping_add((l.v53 as i64))))))))).wrapping_mul(l.v36)));
            let _ = (((l.v81 as i64).wrapping_add(1_i64)), (((l.v67 as i64).wrapping_add((l.v67 as i64))).wrapping_mul((l.v68 as i64))));
            l.v82 = (((((l.v58 as i64).wrapping_sub((l.v59 as i64))).wrapping_add(((l.v58 as i64).wrapping_sub((l.v59 as i64))))).wrapping_mul((l.v68 as i64))) as i128);
            let _ = ((l.v83 as i64), (l.v66 as i64));
            let _ = (((l.v83 as i64).wrapping_add(1_i64)), ((l.v63 as i64).wrapping_mul((l.v64 as i64))));
            l.v84 = ((((l.v61 as i64).wrapping_add((l.v61 as i64))).wrapping_mul((l.v64 as i64))) as i128);
            let _ = ((l.v85 as i64), (l.v60 as i64));
            let _ = (((l.v85 as i64).wrapping_add(1_i64)), (l.v57 as i64));
            let _ = (l.v86, (l.v54 as i64));
            let _ = ((l.v69 as i64), 0_i64);
            let _ = (((l.v69 as i64).wrapping_add(1_i64)), l.a2);
            let _ = ((l.v86.wrapping_add(8_i64)), (l.v69 as i64));
            let _ = ((l.v86.wrapping_add(24_i64)), (l.a2.wrapping_add(1_i64)));
            l.v87 = 4607182418800017408_i64;
            return Some(if (l.v46 < 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = ((l.a1.wrapping_add(112_i64)), (l.v86.wrapping_add(32_i64)));
            let _ = ((l.a1.wrapping_add(120_i64)), l.v87);
            let _ = ((l.a1.wrapping_add(96_i64)), (l.v86.wrapping_add(16_i64)));
            let _ = ((l.a1.wrapping_add(80_i64)), l.v86);
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v85 as i64));
            l.v71 = ((l.v81 as i64) as i128);
            l.v72 = ((l.v82 as i64) as i128);
            l.v73 = ((l.v83 as i64) as i128);
            let _ = ((l.a1.wrapping_add(48_i64)), (l.v84 as i64));
            let _ = ((l.a1.wrapping_add(32_i64)), (l.v73 as i64));
            let _ = ((l.a1.wrapping_add(16_i64)), (l.v72 as i64));
            let _ = (l.a1, (l.v71 as i64));
            return Some(79);
        }
        78 => {
            l.v70 = l.v36;
            let _ = sub_57b060(&[l.a1, l.v88, (l.v81 as i64)]);
            l.v36 = l.v70;
            return Some(79);
        }
        79 => {
            let _ = (l.v10, 1_i64);
            l.v74 = ((l.a1.wrapping_add(16_i64)) as i128);
            l.v75 = ((l.a1.wrapping_add(32_i64)) as i128);
            l.v76 = ((l.a1.wrapping_add(48_i64)) as i128);
            let _ = ((l.v10.wrapping_add(8_i64)), l.a1);
            let _ = ((l.v10.wrapping_add(24_i64)), (l.v74 as i64));
            let _ = ((l.v10.wrapping_add(40_i64)), (l.v75 as i64));
            let _ = ((l.v10.wrapping_add(56_i64)), (l.v76 as i64));
            let _ = ((l.v10.wrapping_add(72_i64)), (l.a1.wrapping_add(64_i64)));
            let _ = ((l.v10.wrapping_add(88_i64)), (l.a1.wrapping_add(80_i64)));
            let _ = ((l.v10.wrapping_add(104_i64)), (l.a1.wrapping_add(96_i64)));
            let _ = ((l.v10.wrapping_add(120_i64)), (l.a1.wrapping_add(112_i64)));
            let _ = free(&[l.v36]);
            let _ = free(&[l.v33]);
            let _ = free(&[l.a2]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x57bc40 | size=1674B | source=crates/kr-airig/src/lib.rs:424
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:424 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57bc40(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: f64) {
    let mut l = Locals57BC40 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        i: 0_i64,
        ptr: 0_i64,
        ptra: 0_i64,
        v10: 0_i64,
        v11: 0_i128,
        v12: 0_i128,
        v13: 0_i128,
        v14: 0_u64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_u64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i128,
        v22: 0_i128,
        v24: 0_u64,
        v25: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i128,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i128,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0.0_f64,
        v48: 0.0_f64,
        v49: 0.0_f64,
        v50: 0.0_f64,
        v51: 0.0_f64,
        v52: 0.0_f64,
        v53: 0.0_f64,
        v54: 0.0_f64,
        v55: 0.0_f64,
        v56: 0.0_f64,
        v57: 0.0_f64,
        v58: 0.0_f64,
        v59: 0.0_f64,
        v60: 0.0_f64,
        v61: 0.0_f64,
        v62: 0.0_f64,
        v63: 0.0_f64,
        v64: 0.0_f64,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0_i128,
        v7: 0_u64,
        v70: 0_i64,
        v71: 0_i128,
        v72: 0_i128,
        v73: 0_i128,
        v74: 0_i128,
        v75: 0_i128,
        v76: 0_i128,
        v80: 0_i64,
        v81: 0_i128,
        v82: 0_i128,
        v83: 0_i128,
        v84: 0_i128,
        v85: 0_i128,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_57bc40_part0(&mut l, _pc),
            1 => sub_57bc40_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x57b2b0 | size=1153B | source=crates/kr-airig/src/lib.rs:466
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:462 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57b2b0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: u64 = 0_u64;
    let mut v11: f64 = 0.0_f64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: f64 = 0.0_f64;
    let mut v14: f64 = 0.0_f64;
    let mut v15: f64 = 0.0_f64;
    let mut v16: f64 = 0.0_f64;
    let mut v17: f64 = 0.0_f64;
    let mut v18: f64 = 0.0_f64;
    let mut v19: f64 = 0.0_f64;
    let mut v20: f64 = 0.0_f64;
    let mut v21: f64 = 0.0_f64;
    let mut v22: f64 = 0.0_f64;
    let mut v23: f64 = 0.0_f64;
    let mut v24: f64 = 0.0_f64;
    let mut v25: f64 = 0.0_f64;
    let mut v26: f64 = 0.0_f64;
    let mut v27: f64 = 0.0_f64;
    let mut v28: f64 = 0.0_f64;
    let mut v29: f64 = 0.0_f64;
    let mut v30: f64 = 0.0_f64;
    let mut v31: f64 = 0.0_f64;
    let mut v32: f64 = 0.0_f64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: f64 = 0.0_f64;
    let mut v35: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v40: i64 = 0_i64;
    let mut v41: i64 = 0_i64;
    let mut v42: u64 = 0_u64;
    let mut v43: bool = false;
    let mut v44: i64 = 0_i64;
    let mut v45: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i64 = 0_i64;
    let mut v49: i64 = 0_i64;
    let mut v50: i128 = 0_i128;
    let mut v51: i128 = 0_i128;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: i128 = 0_i128;
    let mut v55: i128 = 0_i128;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memmove = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memset = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57b060 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v45 = 0_i64;
                src = 0_i64;
                v47 = 0_i64;
                v48 = a1;
                _pc = if (a4 < 0_i64) { 1 } else { 3 };
            }
            1 => {
                v6 = 0_i64;
                v43 = (1_i64 != 0_i64);
                v7 = 0_i64;
                _pc = 16;
            }
            2 => {
                _pc = 3;
            }
            3 => {
                v40 = a4;
                let _ = sub_177620(&[v45]);
                v44 = v45;
                v41 = src;
                let _ = (src, v40);
                v47 = 1_i64;
                _pc = if (v40 >= (a3 as i64)) { 4 } else { 6 };
            }
            4 => {
                _pc = 5;
            }
            5 => {
                let _ = sub_172658(&[v40, (a3 as i64), 0_i64]);
                _pc = 6;
            }
            6 => {
                v40 = (a2.wrapping_add(((168_i64.wrapping_mul(v40)).wrapping_add(56_i64))));
                v7 = 1_i64;
                _pc = if (v40 >= 0_i64) { 7 } else { 15 };
            }
            7 => {
                v42 = (8_i64 as u64);
                _pc = 8;
            }
            8 => {
                _pc = if (v7 == v44) { 9 } else { 10 };
            }
            9 => {
                let _ = sub_177620(&[v45]);
                v44 = v45;
                v41 = src;
                _pc = 10;
            }
            10 => {
                let _ = memmove(&[(v41.wrapping_add(1_i64)), v41, (v42 as i64)]);
                let _ = (v41, v40);
                v47 = 0_i64;
                _pc = if (v40 >= (a3 as i64)) { 11 } else { 13 };
            }
            11 => {
                _pc = 5;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                v40 = (a2.wrapping_add(((168_i64.wrapping_mul(v40)).wrapping_add(56_i64))));
                v42 = ((v42 as i64).wrapping_add(8_i64) as u64);
                _pc = if (v40 >= 0_i64) { 8 } else { 14 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v6 = src;
                v43 = ((if (v45 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                _pc = 16;
            }
            16 => {
                let _ = (((v49.wrapping_add(0_i64)).wrapping_add(0_i64)), ((1.0_f64).to_bits() as i64));
                let _ = memset(&[((v49.wrapping_add(0_i64)).wrapping_add(1_i64)), 0_i64, 32_i64]);
                let _ = (((v49.wrapping_add(2_i64)).wrapping_add(1_i64)), ((1.0_f64).to_bits() as i64));
                v50 = (0_i64 as i128);
                v51 = (0_i64 as i128);
                let _ = ((v52.wrapping_add(0_i64)), 4607182418800017408_i64);
                let _ = memset(&[(v52.wrapping_add(1_i64)), 0_i64, 32_i64]);
                let _ = ((v52.wrapping_add(5_i64)), 4607182418800017408_i64);
                _pc = if (v7 != 0_i64) { 17 } else { 22 };
            }
            17 => {
                v8 = (8_i64.wrapping_mul(v7));
                v9 = 0_i64;
                _pc = 18;
            }
            18 => {
                v10 = ((v6.wrapping_add(v9)) as u64);
                _pc = if ((v10 as i64) >= (a3 as i64)) { 19 } else { 20 };
            }
            19 => {
                let _ = sub_172658(&[(v10 as i64), (a3 as i64), 0_i64]);
                _pc = 20;
            }
            20 => {
                v11 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(88_i64)))) as f64);
                v12 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(104_i64)))) as f64);
                v13 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(112_i64)))) as f64);
                v14 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(136_i64)))) as f64);
                v15 = (((v11 as i64).wrapping_mul((v11 as i64))) as f64);
                v16 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(96_i64)))) as f64);
                v17 = (((v11 as i64).wrapping_mul((v16 as i64))) as f64);
                v18 = (((v16 as i64).wrapping_mul((v16 as i64))) as f64);
                v19 = (((((1.0_f64).to_bits() as i64).wrapping_sub(((v15 as i64).wrapping_add(((v18 as i64).wrapping_add(((v15 as i64).wrapping_add((v18 as i64))))))))).wrapping_mul((v14 as i64))) as f64);
                v20 = (((v16 as i64).wrapping_mul((v12 as i64))) as f64);
                v21 = (((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(88_i64)))).wrapping_mul((v13 as i64))) as f64);
                v22 = (((((v20 as i64).wrapping_sub((v21 as i64))).wrapping_add(((v20 as i64).wrapping_sub((v21 as i64))))).wrapping_mul((v14 as i64))) as f64);
                v23 = (((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(88_i64)))).wrapping_mul((v12 as i64))) as f64);
                v24 = (((v16 as i64).wrapping_mul((v13 as i64))) as f64);
                v25 = ((((v23 as i64).wrapping_add(((v24 as i64).wrapping_add(((v23 as i64).wrapping_add((v24 as i64))))))).wrapping_mul((v14 as i64))) as f64);
                v26 = (((v21 as i64).wrapping_add((v20 as i64))) as f64);
                v27 = (((v12 as i64).wrapping_mul((v12 as i64))) as f64);
                v28 = ((((1.0_f64).to_bits() as i64).wrapping_sub(((v15 as i64).wrapping_add(((v27 as i64).wrapping_add(((v15 as i64).wrapping_add((v27 as i64))))))))) as f64);
                v29 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(128_i64)))) as f64);
                v30 = (((v12 as i64).wrapping_mul((v13 as i64))) as f64);
                v31 = (((((v17 as i64).wrapping_sub((v30 as i64))).wrapping_add(((v17 as i64).wrapping_sub((v30 as i64))))).wrapping_mul((v29 as i64))) as f64);
                v32 = (((v30 as i64).wrapping_add((v17 as i64))) as f64);
                v33 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(120_i64)))) as f64);
                v34 = (((((v23 as i64).wrapping_sub((v24 as i64))).wrapping_add(((v23 as i64).wrapping_sub((v24 as i64))))).wrapping_mul((v33 as i64))) as f64);
                let _ = ((v35 as i64), 0_i64);
                let _ = (((v35 as i64).wrapping_add(1_i64)), (a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(64_i64)))));
                let _ = ((v53.wrapping_add(0_i64)), ((((1.0_f64).to_bits() as i64).wrapping_sub(((v27 as i64).wrapping_add(((v18 as i64).wrapping_add(((v27 as i64).wrapping_add((v18 as i64))))))))).wrapping_mul((v33 as i64))));
                let _ = ((v53.wrapping_add(1_i64)), (((v32 as i64).wrapping_add((v32 as i64))).wrapping_mul((v33 as i64))));
                let _ = ((v53.wrapping_add(2_i64)), (v34 as i64));
                let _ = ((v53.wrapping_add(3_i64)), ((0.0_f64).to_bits() as i64));
                let _ = ((v53.wrapping_add(4_i64)), (v31 as i64));
                let _ = ((v53.wrapping_add(5_i64)), ((v28 as i64).wrapping_mul((v29 as i64))));
                let _ = ((v53.wrapping_add(6_i64)), (((v26 as i64).wrapping_add((v26 as i64))).wrapping_mul((v29 as i64))));
                let _ = ((v53.wrapping_add(7_i64)), ((0.0_f64).to_bits() as i64));
                let _ = ((v53.wrapping_add(8_i64)), (v25 as i64));
                let _ = ((v53.wrapping_add(9_i64)), (v22 as i64));
                let _ = ((v53.wrapping_add(10_i64)), (v19 as i64));
                v54 = ((v35 as i64) as i128);
                v55 = ((a2.wrapping_add(((168_i64.wrapping_mul((v10 as i64))).wrapping_add(72_i64)))) as i128);
                v56 = 4607182418800017408_i64;
                let _ = sub_57b060(&[v57, v49, v53]);
                let _ = qmemcpy(&[v52, v58, 0_i64]);
                v51 = ((v57.wrapping_add(4_i64)) as i128);
                v50 = ((v57.wrapping_add(3_i64)) as i128);
                let _ = qmemcpy(&[v49, v57, 0_i64]);
                v9 = (v9 as i64).wrapping_add(8_i64);
                _pc = if (v8 != v9) { 18 } else { 21 };
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if (!((v43 as i64) != 0_i64)) { 23 } else { 24 };
            }
            23 => {
                let _ = free(&[v6]);
                _pc = 24;
            }
            24 => {
                result = v48;
                let _ = qmemcpy(&[(v48.wrapping_add(5_i64)), v52, 48_i64]);
                let _ = ((result.wrapping_add(4_i64)), (v51 as i64));
                v37 = ((v49.wrapping_add(0_i64)) as i128);
                v38 = ((v49.wrapping_add(1_i64)) as i128);
                v39 = ((v49.wrapping_add(2_i64)) as i128);
                let _ = ((result.wrapping_add(3_i64)), (v50 as i64));
                let _ = ((result.wrapping_add(2_i64)), (v39 as i64));
                let _ = ((result.wrapping_add(1_i64)), (v38 as i64));
                let _ = (result, (v37 as i64));
                return result;
            }
            25 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=187 | chunks=5
#[allow(dead_code)]
struct Locals577710 {
    a1: i64,
    a2: u64,
    a3: i64,
    a4: u64,
    a5: i8,
    a6: i64,
    v10: i64,
    v11: u64,
    v12: u64,
    v13: u64,
    v14: u64,
    v15: u64,
    v16: u32,
    v17: u64,
    v18: u64,
    v19: u8,
    v20: u64,
    v21: i64,
    v22: i64,
    v23: i8,
    v24: i64,
    v25: u64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: u64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i128,
    v37: i128,
    v38: i128,
    v39: u64,
    v40: i64,
    v41: u64,
    v42: u64,
    v43: u64,
    v44: u64,
    v45: u64,
    v46: u64,
    v47: u64,
    v48: i64,
    v49: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: u64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: i64,
    v60: u64,
    v61: u64,
    v62: u64,
    v63: i64,
    v64: i64,
    v65: f64,
    v66: f64,
    v67: i64,
    v68: u64,
    v69: f64,
    v7: i32,
    v70: f64,
    v71: i64,
    v72: u64,
    v73: i64,
    v74: u64,
    v75: u64,
    v76: u64,
    v78: i8,
    v79: u8,
    v8: u64,
    v80: u64,
    v82: u64,
    v84: u64,
    v85: u64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: i64,
    v94: i64,
}

// split-helper 1/5 | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_577710_part0(l: &mut Locals577710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a2 as i64) >= 2_i64) { 1 } else { 186 });
        }
        1 => {
            l.v7 = (l.a3 as i32);
            return Some(if ((((l.a2 as i64) | ((l.a2 as i64).wrapping_add(4611686018427387903_i64))).wrapping_shr((32_i64 as u32))) != 0_i64) { 2 } else { 9 });
        }
        2 => {
            l.v84 = (({ let _d = (l.a2 as i64); if _d == 0 { 0_i64 } else { ((l.a2 as i64).wrapping_add(4611686018427387903_i64)).wrapping_div(_d) } }) as u64);
            l.v8 = ((l.a2 as i64) as u64);
            return Some(if ((l.a2 as i64) < 4097_i64) { 3 } else { 8 });
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v9 = (((l.a2 as i64).wrapping_sub(((l.v8 as i64).wrapping_shr((1_i64 as u32))))) as u64);
            l.v10 = 64_i64;
            return Some(if ((l.v9 as i64) < 64_i64) { 5 } else { 6 });
        }
        5 => {
            l.v10 = (l.v9 as i64);
            return Some(6);
        }
        6 => {
            l.v80 = (l.v10 as u64);
            return Some(14);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(13);
        }
        9 => {
            l.v84 = (({ let _d = (l.a2 as i64); if _d == 0 { 0_i64 } else { ((l.a2 as i64).wrapping_sub(1_i64)).wrapping_div(_d) } }) as u64);
            l.v8 = ((l.a2 as i64) as u64);
            return Some(if ((l.a2 as i64) < 4097_i64) { 10 } else { 12 });
        }
        10 => {
            return Some(4);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = _BitScanReverse64(&[(l.v11 as i64), ((l.v8 as i64) | 1_i64)]);
            l.v80 = ((((1_i64.wrapping_shl((((l.v11 as i64).wrapping_sub(((l.v11 as i64).wrapping_shr((1_i64 as u32))))) as u32))).wrapping_add(((l.a2 as i64).wrapping_shr((((l.v11 as i64).wrapping_sub(((l.v11 as i64).wrapping_shr((1_i64 as u32))))) as u32))))).wrapping_shr((1_i64 as u32))) as u64);
            return Some(14);
        }
        14 => {
            l.v88 = (l.a1.wrapping_add(16_i64));
            l.v87 = (l.a1.wrapping_sub(16_i64));
            l.v89 = (l.a1.wrapping_sub(8_i64));
            l.v12 = (1_i64 as u64);
            l.v13 = (0_i64 as u64);
            l.v14 = (0_i64 as u64);
            l.v74 = ((l.a4 as i64) as u64);
            l.v91 = ((l.a2 as i64) as u64);
            return Some(15);
        }
        15 => {
            return Some(if true { 16 } else { 185 });
        }
        16 => {
            l.v73 = (l.a1.wrapping_add((8_i64.wrapping_mul((l.v13 as i64)))));
            l.v15 = (((l.a2 as i64).wrapping_sub((l.v13 as i64))) as u64);
            l.v82 = ((l.v13 as i64) as u64);
            return Some(if ((l.a2 as i64) <= (l.v13 as i64)) { 17 } else { 22 });
        }
        17 => {
            l.v19 = (0_i64 as u8);
            l.v85 = (1_i64 as u64);
            return Some(if ((l.v14 as i64) >= 2_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(86);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(179);
        }
        21 => {
            return Some(22);
        }
        22 => {
            return Some(if ((l.v15 as i64) >= (l.v80 as i64)) { 23 } else { 76 });
        }
        23 => {
            l.v20 = (((l.a2 as i64).wrapping_sub((l.v13 as i64))) as u64);
            return Some(if ((l.v15 as i64) < 2_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(68);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v75 = ((l.v14 as i64) as u64);
            l.v21 = l.a6;
            l.v22 = (l.v73.wrapping_add(1_i64));
            l.v23 = (sub_577ff0(&[l.a6, l.v22, l.v73]) as i8);
            return Some(if ((l.v23 as i64) != 0_i64) { 27 } else { 40 });
        }
        27 => {
            return Some(if ((l.v20 as i64) == 2_i64) { 28 } else { 30 });
        }
        28 => {
            l.v24 = (l.v73.wrapping_add(2_i64));
            l.v25 = (1_i64 as u64);
            l.v20 = (2_i64 as u64);
            l.v26 = 0_i64;
            l.a4 = ((l.v74 as i64) as u64);
            l.v14 = ((l.v75 as i64) as u64);
            return Some(71);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v78 = ((l.v23 as i64) as i8);
            l.v30 = ((l.v20 as i64) as u64);
            l.v20 = (2_i64 as u64);
            return Some(31);
        }
        31 => {
            return Some(if true { 32 } else { 39 });
        }
        32 => {
            l.v32 = l.v22;
            l.v22 = (l.v73.wrapping_add((l.v20 as i64)));
            return Some(if (sub_577ff0(&[l.v21, l.v22, l.v32]) == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(39);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 36 } else { 38 });
        }
        36 => {
            return Some(50);
        }
        37 => {
            return Some(38);
        }
        38 => {
            return Some(31);
        }
        39 => {
            return Some(54);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_577710_part1(l: &mut Locals577710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5780b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v29 = ((l.v20 as i64) as u64);
            l.v20 = (2_i64 as u64);
            l.a4 = ((l.v74 as i64) as u64);
            l.v14 = ((l.v75 as i64) as u64);
            return Some(if ((l.v29 as i64) == 2_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(68);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v30 = ((l.v29 as i64) as u64);
            l.v78 = (0_i64 as i8);
            return Some(44);
        }
        44 => {
            return Some(if true { 45 } else { 53 });
        }
        45 => {
            l.v31 = l.v22;
            l.v22 = (l.v73.wrapping_add((l.v20 as i64)));
            return Some(if (sub_577ff0(&[l.v21, l.v22, l.v31]) != 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(53);
        }
        47 => {
            return Some(48);
        }
        48 => {
            return Some(if ((l.v30 as i64) == 0_i64) { 49 } else { 52 });
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v20 = ((l.v30 as i64) as u64);
            return Some(53);
        }
        51 => {
            return Some(52);
        }
        52 => {
            return Some(44);
        }
        53 => {
            return Some(54);
        }
        54 => {
            l.a4 = ((l.v74 as i64) as u64);
            l.v13 = ((l.v82 as i64) as u64);
            l.v14 = ((l.v75 as i64) as u64);
            l.v15 = ((l.v30 as i64) as u64);
            return Some(if ((l.v20 as i64) >= (l.v80 as i64)) { 55 } else { 75 });
        }
        55 => {
            return Some(if ((l.v78 as i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(68);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v25 = (((l.v20 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if (((l.v20 as i64).wrapping_shr((1_i64 as u32))) == 0_i64) { 59 } else { 61 });
        }
        59 => {
            return Some(68);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v24 = (l.v73.wrapping_add((l.v20 as i64)));
            return Some(if ((l.v25 as i64) < 4_i64) { 62 } else { 64 });
        }
        62 => {
            l.v26 = 0_i64;
            return Some(71);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v26 = (((l.v20 as i64).wrapping_shr((1_i64 as u32))) & 9223372036854775804_i64);
            l.v33 = (l.v88.wrapping_add((8_i64.wrapping_mul((l.v82 as i64)))));
            l.v34 = (l.v87.wrapping_add(((8_i64.wrapping_mul((l.v20 as i64))).wrapping_add((8_i64.wrapping_mul((l.v82 as i64)))))));
            l.v35 = 0_i64;
            return Some(65);
        }
        65 => {
            l.v36 = (_mm_loadu_si128(&[(l.v33.wrapping_sub(1_i64))]) as i128);
            l.v37 = (_mm_loadu_si128(&[l.v33]) as i128);
            l.v38 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v34.wrapping_add(((8_i64.wrapping_mul(l.v35)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v33.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v34.wrapping_add((8_i64.wrapping_mul(l.v35))))]), 78_i64]));
            let _ = (l.v33, (l.v38 as i64));
            let _ = ((l.v34.wrapping_add((8_i64.wrapping_mul(l.v35)))), _mm_shuffle_epi32(&[(l.v36 as i64), 78_i64]));
            let _ = ((l.v34.wrapping_add(((8_i64.wrapping_mul(l.v35)).wrapping_sub(16_i64)))), _mm_shuffle_epi32(&[(l.v37 as i64), 78_i64]));
            l.v35 = (l.v35 as i64).wrapping_sub(4_i64);
            l.v33 = (l.v33 as i64).wrapping_add(2_i64);
            return Some(if (((((l.v20 as i64).wrapping_shr((1_i64 as u32))) & 9223372036854775804_i64).wrapping_neg()) != l.v35) { 65 } else { 66 });
        }
        66 => {
            return Some(if ((l.v25 as i64) == l.v26) { 67 } else { 70 });
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v18 = (((2_i64.wrapping_mul((l.v20 as i64))).wrapping_add(1_i64)) as u64);
            l.v13 = ((l.v82 as i64) as u64);
            return Some(84);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v27 = (l.v24.wrapping_add(((l.v26.wrapping_neg()).wrapping_sub(1_i64))));
            return Some(72);
        }
        72 => {
            l.v28 = (l.v73.wrapping_add(l.v26));
            let _ = ((l.v73.wrapping_add(l.v26)), l.v27);
            let _ = (l.v27, l.v28);
            l.v26 = (l.v26 as i64).wrapping_add(1_i64) as i64;
            l.v27 = (l.v27 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v25 as i64) != l.v26) { 72 } else { 73 });
        }
        73 => {
            return Some(68);
        }
        74 => {
            return Some(75);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(if ((l.a5 as i64) != 0_i64) { 77 } else { 80 });
        }
        77 => {
            l.v16 = ((l.v15 as i64) as u32);
            return Some(if ((l.v15 as i64) >= 32_i64) { 78 } else { 79 });
        }
        78 => {
            l.v16 = (32_i64 as u32);
            return Some(79);
        }
        79 => {
            l.v17 = ((l.v14 as i64) as u64);
            let _ = sub_5780b0(&[l.v73, (l.v16 as i64), (l.v7 as i64), (l.a4 as i64), 0_i64, 0_i64, l.a6]);
            l.v14 = ((l.v17 as i64) as u64);
            l.a4 = ((l.v74 as i64) as u64);
            l.v18 = (((2_i64.wrapping_mul((l.v16 as i64))).wrapping_add(1_i64)) as u64);
            return Some(83);
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_577710_part2(l: &mut Locals577710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_5780b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v15 as i64) >= (l.v80 as i64)) { 81 } else { 82 });
        }
        81 => {
            l.v15 = ((l.v80 as i64) as u64);
            return Some(82);
        }
        82 => {
            l.v18 = ((2_i64.wrapping_mul((l.v15 as i64))) as u64);
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v85 = ((l.v18 as i64) as u64);
            let _ = _BitScanReverse64(&[(l.v39 as i64), (((l.v84 as i64).wrapping_mul(((2_i64.wrapping_mul((l.v13 as i64))).wrapping_sub(((l.v12 as i64).wrapping_shr((1_i64 as u32))))))) ^ ((l.v84 as i64).wrapping_mul((((l.v18 as i64).wrapping_shr((1_i64 as u32))).wrapping_add((2_i64.wrapping_mul((l.v13 as i64))))))))]);
            l.v19 = (((l.v39 as i64) ^ 63_i64) as u8);
            return Some(if ((l.v14 as i64) >= 2_i64) { 85 } else { 178 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v90 = (l.v89.wrapping_add((8_i64.wrapping_mul((l.v13 as i64)))));
            l.v79 = ((l.v19 as i64) as u8);
            return Some(87);
        }
        87 => {
            return Some(if true { 88 } else { 177 });
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(if true { 90 } else { 101 });
        }
        90 => {
            return Some(if ((l.v94.wrapping_add((l.v14 as i64))) < (l.v19 as i64)) { 91 } else { 93 });
        }
        91 => {
            return Some(179);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v14 = (l.v14 as i64).wrapping_sub(1_i64) as u64;
            l.v42 = ((l.v94.wrapping_add(((8_i64.wrapping_mul((l.v14 as i64))).wrapping_add(67_i64)))) as u64);
            l.v43 = (((l.v42 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v44 = (((l.v12 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v41 = ((((l.v42 as i64).wrapping_shr((1_i64 as u32))).wrapping_add(((l.v12 as i64).wrapping_shr((1_i64 as u32))))) as u64);
            return Some(if (((l.v41 as i64) > (l.a4 as i64)) || ((((l.v12 as i64) | (l.v42 as i64)) & 1_i64) != 0_i64)) { 94 } else { 96 });
        }
        94 => {
            return Some(101);
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v12 = ((2_i64.wrapping_mul((l.v41 as i64))) as u64);
            return Some(if ((l.v14 as i64) <= 1_i64) { 97 } else { 100 });
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v14 = (1_i64 as u64);
            return Some(179);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(89);
        }
        101 => {
            l.v40 = (l.a1.wrapping_add((8_i64.wrapping_mul(((l.v13 as i64).wrapping_sub((l.v41 as i64)))))));
            l.v76 = ((l.v14 as i64) as u64);
            return Some(if (((l.v42 as i64) & 1_i64) != 0_i64) { 102 } else { 106 });
        }
        102 => {
            return Some(if (((l.v12 as i64) & 1_i64) != 0_i64) { 103 } else { 105 });
        }
        103 => {
            return Some(108);
        }
        104 => {
            return Some(105);
        }
        105 => {
            return Some(114);
        }
        106 => {
            let _ = _BitScanReverse64(&[(l.v45 as i64), ((l.v43 as i64) | 1_i64)]);
            let _ = sub_5780b0(&[l.v40, (l.v43 as i64), (l.v7 as i64), (l.a4 as i64), ((2_i64.wrapping_mul(((l.v45 as i64) ^ 63_i64))) ^ 126_i64), 0_i64, l.a6]);
            l.v14 = ((l.v76 as i64) as u64);
            l.a4 = ((l.v74 as i64) as u64);
            return Some(if (((l.v12 as i64) & 1_i64) != 0_i64) { 107 } else { 113 });
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v19 = ((l.v79 as i64) as u8);
            return Some(if ((l.v44 as i64) != 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(116);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(173);
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = _BitScanReverse64(&[(l.v46 as i64), ((l.v44 as i64) | 1_i64)]);
            let _ = sub_5780b0(&[(l.v40.wrapping_add((8_i64.wrapping_mul((l.v43 as i64))))), ({ let _ = ((l.v12 as i64).wrapping_shr((1_i64 as u32))); ({ let _ = (l.v7 as i64); ({ let _ = (l.a4 as i64); ({ let _ = ((2_i64.wrapping_mul(((l.v46 as i64) ^ 63_i64))) ^ 126_i64); ({ let _ = 0_i64; l.a6 }) }) }) }) })]);
            l.v14 = ((l.v76 as i64) as u64);
            l.a4 = ((l.v74 as i64) as u64);
            l.v19 = ((l.v79 as i64) as u8);
            return Some(if ((l.v44 as i64) != 0_i64) { 115 } else { 172 });
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(if ((l.v43 as i64) != 0_i64) { 117 } else { 171 });
        }
        117 => {
            l.v47 = ((l.v43 as i64) as u64);
            return Some(if ((l.v44 as i64) < (l.v43 as i64)) { 118 } else { 119 });
        }
        118 => {
            l.v47 = (((l.v12 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(119);
        }
        119 => {
            return Some(if ((l.a4 as i64) >= (l.v47 as i64)) { 120 } else { 170 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_577710_part3(l: &mut Locals577710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        120 => {
            l.v92 = (((l.v43 as i64).wrapping_add(((l.v12 as i64).wrapping_shr((1_i64 as u32))))) as u64);
            l.v93 = l.a6;
            l.v48 = (l.v40.wrapping_add((l.v43 as i64)));
            l.v49 = l.v40;
            return Some(if ((l.v43 as i64) > (l.v44 as i64)) { 121 } else { 122 });
        }
        121 => {
            l.v49 = (l.v40.wrapping_add((l.v43 as i64)));
            return Some(122);
        }
        122 => {
            l.v50 = l.a3;
            let _ = memcpy(&[l.a3, l.v49, (8_i64.wrapping_mul((l.v47 as i64)))]);
            l.v51 = (l.a3.wrapping_add((8_i64.wrapping_mul((l.v47 as i64)))));
            l.v52 = l.v93;
            l.v53 = (l.v93.wrapping_add(1_i64));
            l.v54 = (l.v52.wrapping_add(8_i64));
            l.v55 = ((l.v52.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v43 as i64) <= (l.v44 as i64)) { 123 } else { 146 });
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v58 = ((l.v53.wrapping_add((9_i64.wrapping_mul(l.v48)))) as u64);
            return Some(if ((l.v58 as i64) >= (l.v55 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(126);
        }
        126 => {
            let _ = sub_172658(&[(l.v58 as i64), (l.v55 as i64), 0_i64]);
            return Some(127);
        }
        127 => {
            l.v61 = (((l.v58 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v58 as i64).wrapping_add(3_i64)) >= (l.v55 as i64)) { 128 } else { 130 });
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_172658(&[(l.v61 as i64), (l.v55 as i64), 0_i64]);
            return Some(130);
        }
        130 => {
            l.v62 = (((l.v58 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v58 as i64).wrapping_add(6_i64)) >= (l.v55 as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = sub_172658(&[(l.v62 as i64), (l.v55 as i64), 0_i64]);
            return Some(133);
        }
        133 => {
            l.v67 = l.v50;
            l.v68 = ((l.v53.wrapping_add((9_i64.wrapping_mul(l.v50)))) as u64);
            return Some(if ((l.v68 as i64) >= (l.v55 as i64)) { 134 } else { 135 });
        }
        134 => {
            let _ = sub_172658(&[(l.v53.wrapping_add((9_i64.wrapping_mul(l.v50)))), (l.v55 as i64), 0_i64]);
            return Some(135);
        }
        135 => {
            return Some(if (((l.v68 as i64).wrapping_add(3_i64)) >= (l.v55 as i64)) { 136 } else { 137 });
        }
        136 => {
            let _ = sub_172658(&[((l.v68 as i64).wrapping_add(3_i64)), (l.v55 as i64), 0_i64]);
            return Some(137);
        }
        137 => {
            return Some(if (((l.v68 as i64).wrapping_add(6_i64)) >= (l.v55 as i64)) { 138 } else { 139 });
        }
        138 => {
            let _ = sub_172658(&[((l.v68 as i64).wrapping_add(6_i64)), (l.v55 as i64), 0_i64]);
            return Some(139);
        }
        139 => {
            l.v69 = (((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v58 as i64))).wrapping_add(24_i64)))).wrapping_add(((l.v54.wrapping_add((8_i64.wrapping_mul((l.v58 as i64))))).wrapping_add((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v58 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v70 = (((l.v54.wrapping_add((8_i64.wrapping_mul((l.v68 as i64))))).wrapping_add(((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v68 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v68 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v71 = 0_i64;
            return Some(if ((l.v70 as i64) > (l.v69 as i64)) { 140 } else { 141 });
        }
        140 => {
            l.v67 = l.v48;
            return Some(141);
        }
        141 => {
            let _ = (l.v40, l.v67);
            l.v50 = (l.v50 as i64).wrapping_add((8_i64.wrapping_mul((if ((l.v70 as i64) <= (l.v69 as i64)) { 1_i64 } else { 0_i64 }))));
            l.v40 = (l.v40 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v50 == l.v51) { 142 } else { 144 });
        }
        142 => {
            return Some(145);
        }
        143 => {
            return Some(144);
        }
        144 => {
            l.v71 = (((((l.v71 as i64) >> 8) << 8) | (((if ((l.v70 as i64) > (l.v69 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v48 = (l.v48 as i64).wrapping_add(l.v71);
            return Some(if (l.v48 != l.v73) { 124 } else { 145 });
        }
        145 => {
            return Some(169);
        }
        146 => {
            l.v56 = l.v90;
            return Some(147);
        }
        147 => {
            l.v57 = (l.v51.wrapping_sub(1_i64));
            l.v58 = ((l.v53.wrapping_add((9_i64.wrapping_mul(l.v57)))) as u64);
            return Some(if ((l.v58 as i64) >= (l.v55 as i64)) { 148 } else { 150 });
        }
        148 => {
            return Some(126);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(if (((l.v58 as i64).wrapping_add(3_i64)) >= (l.v55 as i64)) { 151 } else { 152 });
        }
        151 => {
            let _ = sub_172658(&[((l.v58 as i64).wrapping_add(3_i64)), (l.v55 as i64), 0_i64]);
            return Some(152);
        }
        152 => {
            return Some(if (((l.v58 as i64).wrapping_add(6_i64)) >= (l.v55 as i64)) { 153 } else { 154 });
        }
        153 => {
            let _ = sub_172658(&[((l.v58 as i64).wrapping_add(6_i64)), (l.v55 as i64), 0_i64]);
            return Some(154);
        }
        154 => {
            l.v59 = (l.v48.wrapping_sub(1_i64));
            l.v60 = ((l.v53.wrapping_add((9_i64.wrapping_mul(l.v59)))) as u64);
            return Some(if ((l.v60 as i64) >= (l.v55 as i64)) { 155 } else { 156 });
        }
        155 => {
            let _ = sub_172658(&[(l.v53.wrapping_add((9_i64.wrapping_mul(l.v59)))), (l.v55 as i64), 0_i64]);
            return Some(156);
        }
        156 => {
            l.v61 = (((l.v60 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v60 as i64).wrapping_add(3_i64)) >= (l.v55 as i64)) { 157 } else { 159 });
        }
        157 => {
            return Some(129);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v62 = (((l.v60 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v60 as i64).wrapping_add(6_i64)) >= (l.v55 as i64)) { 160 } else { 162 });
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0x577710 | source=crates/kr-airig/src/lib.rs:511 | blocks=160..187
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_577710_part4(l: &mut Locals577710, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse64 = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if x == 0 { 0_i64 } else { (u64::BITS - 1 - (x as u64).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5780b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(132);
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v63 = (l.v48.wrapping_sub(1_i64));
            l.v64 = (l.v51.wrapping_sub(8_i64));
            l.v65 = (((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v58 as i64))).wrapping_add(24_i64)))).wrapping_add(((l.v54.wrapping_add((8_i64.wrapping_mul((l.v58 as i64))))).wrapping_add((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v58 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v66 = (((l.v54.wrapping_add((8_i64.wrapping_mul((l.v60 as i64))))).wrapping_add(((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v60 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v54.wrapping_add(((8_i64.wrapping_mul((l.v60 as i64))).wrapping_add(48_i64)))))))) as f64);
            return Some(if ((l.v66 as i64) > (l.v65 as i64)) { 163 } else { 164 });
        }
        163 => {
            l.v57 = l.v59;
            return Some(164);
        }
        164 => {
            let _ = (l.v56, l.v57);
            l.v48 = (l.v63.wrapping_add((if ((l.v66 as i64) <= (l.v65 as i64)) { 1_i64 } else { 0_i64 })));
            l.v51 = (l.v64.wrapping_add((8_i64.wrapping_mul((if ((l.v66 as i64) > (l.v65 as i64)) { 1_i64 } else { 0_i64 })))));
            return Some(if (l.v48 == l.v40) { 165 } else { 167 });
        }
        165 => {
            return Some(168);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v56 = (l.v56 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v51 != l.a3) { 147 } else { 168 });
        }
        168 => {
            l.v40 = l.v48;
            return Some(169);
        }
        169 => {
            let _ = memcpy(&[l.v40, l.v50, (l.v51.wrapping_sub(l.v50))]);
            l.a4 = ((l.v74 as i64) as u64);
            l.v14 = ((l.v76 as i64) as u64);
            l.v19 = ((l.v79 as i64) as u8);
            l.v41 = ((l.v92 as i64) as u64);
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
            l.v12 = (((2_i64.wrapping_mul((l.v41 as i64))).wrapping_add(1_i64)) as u64);
            l.v7 = (l.a3 as i32);
            l.v13 = ((l.v82 as i64) as u64);
            return Some(if ((l.v14 as i64) <= 1_i64) { 174 } else { 176 });
        }
        174 => {
            return Some(98);
        }
        175 => {
            return Some(176);
        }
        176 => {
            return Some(87);
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(179);
        }
        179 => {
            let _ = ((l.v94.wrapping_add(((8_i64.wrapping_mul((l.v14 as i64))).wrapping_add(67_i64)))), (l.v12 as i64));
            let _ = ((l.v94.wrapping_add(((l.v14 as i64).wrapping_add(1_i64)))), (l.v19 as i64));
            l.a2 = ((l.v91 as i64) as u64);
            return Some(if ((l.v91 as i64) <= (l.v13 as i64)) { 180 } else { 184 });
        }
        180 => {
            return Some(if (((l.v12 as i64) & 1_i64) == 0_i64) { 181 } else { 182 });
        }
        181 => {
            let _ = _BitScanReverse64(&[(l.v72 as i64), ((l.v91 as i64) | 1_i64)]);
            let _ = sub_5780b0(&[l.a1, (l.v91 as i64), (l.v7 as i64), (l.a4 as i64), ((2_i64.wrapping_mul(((l.v72 as i64) ^ 63_i64))) ^ 126_i64), 0_i64, l.a6]);
            return Some(182);
        }
        182 => {
            return None;
        }
        183 => {
            return Some(184);
        }
        184 => {
            l.v14 = (l.v14 as i64).wrapping_add(1_i64) as u64;
            l.v12 = ((l.v85 as i64) as u64);
            l.v13 = ((l.v13 as i64).wrapping_add(((l.v85 as i64).wrapping_shr((1_i64 as u32)))) as u64);
            return Some(15);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x577710 | size=2263B | source=crates/kr-airig/src/lib.rs:511
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_577710(mut a1: i64, mut a2: u64, mut a3: i64, mut a4: u64, mut a5: i8, mut a6: i64) {
    let mut l = Locals577710 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        v10: 0_i64,
        v11: 0_u64,
        v12: 0_u64,
        v13: 0_u64,
        v14: 0_u64,
        v15: 0_u64,
        v16: 0_u32,
        v17: 0_u64,
        v18: 0_u64,
        v19: 0_u8,
        v20: 0_u64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i8,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i128,
        v37: 0_i128,
        v38: 0_i128,
        v39: 0_u64,
        v40: 0_i64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0_u64,
        v44: 0_u64,
        v45: 0_u64,
        v46: 0_u64,
        v47: 0_u64,
        v48: 0_i64,
        v49: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_u64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_i64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_u64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0.0_f64,
        v66: 0.0_f64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0.0_f64,
        v7: 0_i32,
        v70: 0.0_f64,
        v71: 0_i64,
        v72: 0_u64,
        v73: 0_i64,
        v74: 0_u64,
        v75: 0_u64,
        v76: 0_u64,
        v78: 0_i8,
        v79: 0_u8,
        v8: 0_u64,
        v80: 0_u64,
        v82: 0_u64,
        v84: 0_u64,
        v85: 0_u64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_i64,
        v94: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_577710_part0(&mut l, _pc),
            1 => sub_577710_part1(&mut l, _pc),
            2 => sub_577710_part2(&mut l, _pc),
            3 => sub_577710_part3(&mut l, _pc),
            4 => sub_577710_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x577ff0 | size=179B | source=crates/kr-airig/src/lib.rs:511
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_577ff0(mut a1: i64, mut a2: i64, mut a3: i64) -> bool {
    let mut v10: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: u64 = 0_u64;
    let mut v8: u64 = 0_u64;
    let mut v9: u64 = 0_u64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a1;
                v4 = (a1.wrapping_add(1_i64));
                v5 = ((v4.wrapping_add((9_i64.wrapping_mul(a2)))) as u64);
                v6 = ((v3.wrapping_add(16_i64)) as u64);
                _pc = if ((v5 as i64) >= (v6 as i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_172658(&[(v5 as i64), (v6 as i64), 0_i64]);
                _pc = 2;
            }
            2 => {
                v7 = (((v5 as i64).wrapping_add(3_i64)) as u64);
                _pc = if (((v5 as i64).wrapping_add(3_i64)) < (v6 as i64)) { 3 } else { 15 };
            }
            3 => {
                v8 = (((v5 as i64).wrapping_add(6_i64)) as u64);
                _pc = if (((v5 as i64).wrapping_add(6_i64)) >= (v6 as i64)) { 4 } else { 6 };
            }
            4 => {
                _pc = 11;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v9 = (((9_i64.wrapping_mul(a3)).wrapping_add(v4)) as u64);
                _pc = if ((v9 as i64) >= (v6 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172658(&[(v9 as i64), (v6 as i64), 0_i64]);
                _pc = 8;
            }
            8 => {
                v7 = (((v9 as i64).wrapping_add(3_i64)) as u64);
                _pc = if (((v9 as i64).wrapping_add(3_i64)) < (v6 as i64)) { 9 } else { 14 };
            }
            9 => {
                v8 = (((v9 as i64).wrapping_add(6_i64)) as u64);
                _pc = if (((v9 as i64).wrapping_add(6_i64)) >= (v6 as i64)) { 10 } else { 12 };
            }
            10 => {
                _pc = 11;
            }
            11 => {
                let _ = sub_172658(&[(v8 as i64), (v6 as i64), 0_i64]);
                _pc = 12;
            }
            12 => {
                v10 = (v3.wrapping_add(8_i64));
                return ((if (((v10.wrapping_add((8_i64.wrapping_mul((v9 as i64))))).wrapping_add(((v10.wrapping_add(((8_i64.wrapping_mul((v9 as i64))).wrapping_add(24_i64)))).wrapping_add((v10.wrapping_add(((8_i64.wrapping_mul((v9 as i64))).wrapping_add(48_i64)))))))) > ((v10.wrapping_add(((8_i64.wrapping_mul((v5 as i64))).wrapping_add(24_i64)))).wrapping_add(((v10.wrapping_add((8_i64.wrapping_mul((v5 as i64))))).wrapping_add((v10.wrapping_add(((8_i64.wrapping_mul((v5 as i64))).wrapping_add(48_i64))))))))) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = sub_172658(&[(v7 as i64), (v6 as i64), 0_i64]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// split-locals | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=436 | chunks=11
#[allow(dead_code)]
struct Locals5780B0 {
    a1: i64,
    a2: u64,
    a3: u64,
    a4: u64,
    a5: i32,
    a6: i64,
    a7: i64,
    dest: i64,
    desta: i64,
    destb: i64,
    i: u64,
    j: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: f64,
    v103: u64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: f64,
    v108: u64,
    v109: i64,
    v11: u64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: f64,
    v116: f64,
    v117: u64,
    v118: u64,
    v119: u64,
    v12: u64,
    v120: u64,
    v121: u64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i128,
    v126: i64,
    v127: i64,
    v128: bool,
    v129: bool,
    v13: u64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: bool,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v138: bool,
    v139: bool,
    v140: i64,
    v141: i64,
    v142: bool,
    v143: bool,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: bool,
    v149: i64,
    v15: u64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: bool,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: u64,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: f64,
    v164: i64,
    v165: u64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: f64,
    v174: i64,
    v175: i64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: bool,
    v181: i64,
    v182: i64,
    v183: bool,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: bool,
    v189: i64,
    v19: i64,
    v193: i64,
    v194: i64,
    v196: i64,
    v197: i64,
    v198: i64,
    v199: i64,
    v20: i8,
    v200: i64,
    v201: u64,
    v202: i64,
    v203: i64,
    v204: i64,
    v205: i64,
    v206: i64,
    v207: i64,
    v208: i64,
    v209: bool,
    v21: i64,
    v210: i64,
    v211: i64,
    v212: i32,
    v213: i32,
    v214: i64,
    v216: i64,
    v218: bool,
    v219: i64,
    v22: i8,
    v220: i64,
    v221: i64,
    v222: u64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: i64,
    v227: bool,
    v228: i64,
    v23: i64,
    v24: u64,
    v25: i64,
    v26: u64,
    v27: u64,
    v28: i64,
    v30: u64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: u64,
    v37: u64,
    v38: u64,
    v39: i64,
    v40: u64,
    v41: u64,
    v42: u64,
    v43: f64,
    v44: f64,
    v45: u64,
    v46: i64,
    v47: i64,
    v48: u64,
    v49: i64,
    v50: f64,
    v51: u64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: f64,
    v56: u64,
    v57: i64,
    v58: i64,
    v59: i64,
    v60: f64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: u64,
    v67: f64,
    v68: f64,
    v69: u64,
    v70: u64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i128,
    v76: u64,
    v77: i64,
    v78: u64,
    v79: i64,
    v8: u64,
    v80: u64,
    v82: u64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: u64,
    v88: u64,
    v89: u64,
    v90: i64,
    v91: f64,
    v92: f64,
    v93: u64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: f64,
    v98: u64,
    v99: i64,
}

// split-helper 1/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part0(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_577710 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_579860 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v184;
            // _BOOL8 v215;
            l.v8 = ((l.a2 as i64) as u64);
            return Some(if ((l.a2 as i64) < 33_i64) { 1 } else { 3 });
        }
        1 => {
            return Some(293);
        }
        2 => {
            return Some(3);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v226 = (l.a1.wrapping_add(2_i64));
            l.v15 = ((l.v8 as i64) as u64);
            l.desta = l.a1;
            return Some(5);
        }
        5 => {
            return Some(if true { 6 } else { 173 });
        }
        6 => {
            return Some(if ((l.a5 as i64) == 0_i64) { 7 } else { 9 });
        }
        7 => {
            let _ = sub_577710(&[l.a1, (l.v15 as i64), (l.a3 as i64), (l.a4 as i64), 1_i64, l.a7]);
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            l.v212 = ((l.a5 as i64) as i32);
            l.v16 = (l.a1.wrapping_add((4_i64.wrapping_mul(((l.v15 as i64).wrapping_shr((3_i64 as u32)))))));
            l.v17 = (l.a1.wrapping_add((7_i64.wrapping_mul(((l.v15 as i64).wrapping_shr((3_i64 as u32)))))));
            l.v201 = ((l.v15 as i64) as u64);
            return Some(if ((l.v15 as i64) >= 64_i64) { 10 } else { 11 });
        }
        10 => {
            l.v23 = sub_579860(&[l.a1, ({ let _ = (l.a1.wrapping_add((4_i64.wrapping_mul(((l.v15 as i64).wrapping_shr((3_i64 as u32))))))); ({ let _ = l.v17; ({ let _ = ((l.v15 as i64).wrapping_shr((3_i64 as u32))); l.a7 }) }) })]);
            return Some(16);
        }
        11 => {
            l.v18 = l.a7;
            l.v19 = l.desta;
            l.v207 = l.v16;
            l.v20 = (sub_577ff0(&[l.a7, l.desta, l.v16]) as i8);
            l.v21 = l.v19;
            l.a1 = l.desta;
            l.v221 = l.v17;
            l.v22 = (sub_577ff0(&[l.v18, l.v21, l.v17]) as i8);
            l.v23 = l.desta;
            return Some(if ((l.v20 as i64) == (l.v22 as i64)) { 12 } else { 15 });
        }
        12 => {
            return Some(if (sub_577ff0(&[l.v18, l.v207, l.v221]) != (l.v20 as i64)) { 13 } else { 14 });
        }
        13 => {
            l.v16 = l.v17;
            return Some(14);
        }
        14 => {
            l.v23 = l.v16;
            return Some(15);
        }
        15 => {
            return Some(16);
        }
        16 => {
            l.v213 = (((l.v212 as i64).wrapping_sub(1_i64)) as i32);
            l.v194 = (l.v23.wrapping_sub(l.a1));
            l.v24 = (((l.v23.wrapping_sub(l.a1)).wrapping_shr((3_i64 as u32))) as u64);
            l.v25 = l.v23;
            l.v228 = l.v23;
            l.v26 = ((l.v201 as i64) as u64);
            return Some(if ((l.a6 != 0_i64) && (!(sub_577ff0(&[l.a7, l.a6, l.v25]) != 0_i64))) { 17 } else { 19 });
        }
        17 => {
            return Some(173);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if ((l.a4 as i64) < (l.v201 as i64)) { 20 } else { 22 });
        }
        20 => {
            return Some(175);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v208 = l.a7;
            l.v27 = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v201 as i64))))) as u64);
            l.v8 = (0_i64 as u64);
            l.v28 = l.a1;
            l.v222 = ((l.v24 as i64) as u64);
            l.i = ((l.v24 as i64) as u64);
            return Some(23);
        }
        23 => {
            return Some(if true { 24 } else { 152 });
        }
        24 => {
            l.v30 = (0_i64 as u64);
            return Some(if ((l.i as i64) >= 3_i64) { 26 } else { 27 });
        }
        25 => {
            l.i = ((l.v201 as i64) as u64);
            return Some(23);
        }
        26 => {
            l.v30 = (((l.i as i64).wrapping_sub(3_i64)) as u64);
            return Some(27);
        }
        27 => {
            l.v31 = (l.a1.wrapping_add((l.v30 as i64)));
            return Some(if (l.v28 < l.v31) { 28 } else { 99 });
        }
        28 => {
            l.v32 = (9_i64.wrapping_mul((l.a1.wrapping_add(l.v194))));
            l.v33 = l.v208;
            l.v34 = (l.v208.wrapping_add(1_i64));
            l.v35 = ((l.v33.wrapping_add(16_i64)) as u64);
            l.v36 = ((l.v34.wrapping_add(l.v32)) as u64);
            return Some(if ((l.v34.wrapping_add(l.v32)) < (l.v35 as i64)) { 29 } else { 97 });
        }
        29 => {
            l.v37 = ((l.v34.wrapping_add((l.v32.wrapping_add(3_i64)))) as u64);
            return Some(if ((l.v37 as i64) < (l.v35 as i64)) { 30 } else { 85 });
        }
        30 => {
            l.v38 = ((l.v34.wrapping_add((l.v32.wrapping_add(6_i64)))) as u64);
            return Some(if ((l.v38 as i64) < (l.v35 as i64)) { 31 } else { 83 });
        }
        31 => {
            l.v39 = (l.v33.wrapping_add(8_i64));
            return Some(32);
        }
        32 => {
            return Some(if true { 33 } else { 81 });
        }
        33 => {
            l.v40 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v28)))) as u64);
            return Some(if ((l.v40 as i64) >= (l.v35 as i64)) { 34 } else { 36 });
        }
        34 => {
            l.v87 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v28)))) as u64);
            return Some(341);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v41 = (((l.v40 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v40 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 37 } else { 39 });
        }
        37 => {
            return Some(81);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v42 = (((l.v40 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v40 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 40 } else { 42 });
        }
        _ => None,
    }
}

// split-helper 2/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part1(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        40 => {
            return Some(134);
        }
        41 => {
            return Some(42);
        }
        42 => {
            l.v43 = (((l.v39.wrapping_add((8_i64.wrapping_mul((l.v40 as i64))))).wrapping_add(((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v40 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v40 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v44 = (((l.v39.wrapping_add((8_i64.wrapping_mul((l.v36 as i64))))).wrapping_add(((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v45 = (((l.v27 as i64).wrapping_sub(8_i64)) as u64);
            l.v46 = 0_i64;
            return Some(if ((l.v44 as i64) > (l.v43 as i64)) { 43 } else { 44 });
        }
        43 => {
            l.v45 = ((l.a3 as i64) as u64);
            return Some(44);
        }
        44 => {
            let _ = (((l.v45 as i64).wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), l.v28);
            l.v47 = (l.v28.wrapping_add(1_i64));
            l.v48 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v47)))) as u64);
            return Some(if ((l.v48 as i64) >= (l.v35 as i64)) { 45 } else { 47 });
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = sub_172658(&[(l.v48 as i64), (l.v35 as i64), 0_i64]);
            return Some(47);
        }
        47 => {
            l.v41 = (((l.v48 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 48 } else { 50 });
        }
        48 => {
            return Some(81);
        }
        49 => {
            return Some(50);
        }
        50 => {
            l.v42 = (((l.v48 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 51 } else { 53 });
        }
        51 => {
            return Some(134);
        }
        52 => {
            return Some(53);
        }
        53 => {
            l.v46 = (((((l.v46 as i64) >> 8) << 8) | (((if ((l.v44 as i64) > (l.v43 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v49 = (l.v46.wrapping_add((l.v8 as i64)));
            l.v50 = (((l.v39.wrapping_add((8_i64.wrapping_mul((l.v48 as i64))))).wrapping_add(((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v51 = (((l.v27 as i64).wrapping_sub(16_i64)) as u64);
            l.v52 = 0_i64;
            return Some(if ((l.v44 as i64) > (l.v50 as i64)) { 54 } else { 55 });
        }
        54 => {
            l.v51 = ((l.a3 as i64) as u64);
            return Some(55);
        }
        55 => {
            let _ = (((l.v51 as i64).wrapping_add((8_i64.wrapping_mul(l.v49)))), l.v47);
            l.v53 = (l.v28.wrapping_add(2_i64));
            l.v48 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v53)))) as u64);
            return Some(if ((l.v48 as i64) >= (l.v35 as i64)) { 56 } else { 58 });
        }
        56 => {
            return Some(46);
        }
        57 => {
            return Some(58);
        }
        58 => {
            l.v41 = (((l.v48 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 59 } else { 61 });
        }
        59 => {
            return Some(81);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v42 = (((l.v48 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 62 } else { 64 });
        }
        62 => {
            return Some(134);
        }
        63 => {
            return Some(64);
        }
        64 => {
            l.v52 = (((((l.v52 as i64) >> 8) << 8) | (((if ((l.v44 as i64) > (l.v50 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v54 = (l.v52.wrapping_add(l.v49));
            l.v55 = (((l.v39.wrapping_add((8_i64.wrapping_mul((l.v48 as i64))))).wrapping_add(((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v56 = (((l.v27 as i64).wrapping_sub(24_i64)) as u64);
            l.v57 = 0_i64;
            return Some(if ((l.v44 as i64) > (l.v55 as i64)) { 65 } else { 66 });
        }
        65 => {
            l.v56 = ((l.a3 as i64) as u64);
            return Some(66);
        }
        66 => {
            let _ = (((l.v56 as i64).wrapping_add((8_i64.wrapping_mul(l.v54)))), l.v53);
            l.v58 = (l.v28.wrapping_add(3_i64));
            l.v48 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v58)))) as u64);
            return Some(if ((l.v48 as i64) >= (l.v35 as i64)) { 67 } else { 69 });
        }
        67 => {
            return Some(46);
        }
        68 => {
            return Some(69);
        }
        69 => {
            l.v41 = (((l.v48 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 70 } else { 72 });
        }
        70 => {
            return Some(81);
        }
        71 => {
            return Some(72);
        }
        72 => {
            l.v42 = (((l.v48 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v48 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 73 } else { 75 });
        }
        73 => {
            return Some(134);
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v57 = (((((l.v57 as i64) >> 8) << 8) | (((if ((l.v44 as i64) > (l.v55 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v59 = (l.v57.wrapping_add(l.v54));
            l.v60 = (((l.v39.wrapping_add((8_i64.wrapping_mul((l.v48 as i64))))).wrapping_add(((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v39.wrapping_add(((8_i64.wrapping_mul((l.v48 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v27 = ((l.v27 as i64).wrapping_sub(32_i64) as u64);
            l.v61 = ((l.v27 as i64) as u64);
            return Some(if ((l.v44 as i64) > (l.v60 as i64)) { 76 } else { 77 });
        }
        76 => {
            l.v61 = ((l.a3 as i64) as u64);
            return Some(77);
        }
        77 => {
            let _ = (((l.v61 as i64).wrapping_add((8_i64.wrapping_mul(l.v59)))), l.v58);
            l.v8 = ((l.v59.wrapping_add((if ((l.v44 as i64) > (l.v60 as i64)) { 1_i64 } else { 0_i64 }))) as u64);
            l.v28 = (l.v28 as i64).wrapping_add(4_i64);
            return Some(if (l.v28 >= l.v31) { 78 } else { 80 });
        }
        78 => {
            return Some(100);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part2(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        80 => {
            return Some(32);
        }
        81 => {
            return Some(82);
        }
        82 => {
            let _ = sub_172658(&[(l.v41 as i64), (l.v35 as i64), 0_i64]);
            return Some(83);
        }
        83 => {
            return Some(124);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v87 = (((9_i64.wrapping_mul(l.v28)).wrapping_add(l.v34)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 87 } else { 89 });
        }
        87 => {
            return Some(341);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v41 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 90 } else { 92 });
        }
        90 => {
            return Some(82);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v42 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) < (l.v35 as i64)) { 93 } else { 95 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = sub_172658(&[(l.v37 as i64), (l.v35 as i64), 0_i64]);
            return Some(95);
        }
        95 => {
            return Some(134);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(136);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            l.a1 = l.desta;
            l.v62 = (l.desta.wrapping_add((l.i as i64)));
            return Some(if (l.v28 < l.v62) { 101 } else { 147 });
        }
        101 => {
            l.v63 = l.v208;
            l.v34 = (l.v208.wrapping_add(1_i64));
            l.v35 = ((l.v63.wrapping_add(16_i64)) as u64);
            l.v64 = (9_i64.wrapping_mul((l.desta.wrapping_add(l.v194))));
            l.v36 = ((l.v34.wrapping_add(l.v64)) as u64);
            return Some(if ((l.v34.wrapping_add(l.v64)) < (l.v35 as i64)) { 102 } else { 135 });
        }
        102 => {
            l.v37 = ((l.v34.wrapping_add((l.v64.wrapping_add(3_i64)))) as u64);
            return Some(if ((l.v37 as i64) >= (l.v35 as i64)) { 103 } else { 105 });
        }
        103 => {
            return Some(86);
        }
        104 => {
            return Some(105);
        }
        105 => {
            l.v38 = ((l.v34.wrapping_add((l.v64.wrapping_add(6_i64)))) as u64);
            return Some(if ((l.v38 as i64) < (l.v35 as i64)) { 106 } else { 123 });
        }
        106 => {
            l.v65 = (l.v63.wrapping_add(8_i64));
            return Some(107);
        }
        107 => {
            return Some(if true { 108 } else { 122 });
        }
        108 => {
            l.v66 = ((l.v34.wrapping_add((9_i64.wrapping_mul(l.v28)))) as u64);
            return Some(if ((l.v66 as i64) >= (l.v35 as i64)) { 109 } else { 110 });
        }
        109 => {
            let _ = sub_172658(&[(l.v34.wrapping_add((9_i64.wrapping_mul(l.v28)))), (l.v35 as i64), 0_i64]);
            return Some(110);
        }
        110 => {
            l.v41 = (((l.v66 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v66 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 111 } else { 113 });
        }
        111 => {
            return Some(82);
        }
        112 => {
            return Some(113);
        }
        113 => {
            l.v42 = (((l.v66 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v66 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 114 } else { 116 });
        }
        114 => {
            return Some(134);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.v67 = (((l.v65.wrapping_add((8_i64.wrapping_mul((l.v66 as i64))))).wrapping_add(((l.v65.wrapping_add(((8_i64.wrapping_mul((l.v66 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v65.wrapping_add(((8_i64.wrapping_mul((l.v66 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v68 = (((l.v65.wrapping_add((8_i64.wrapping_mul((l.v36 as i64))))).wrapping_add(((l.v65.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v65.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v27 = ((l.v27 as i64).wrapping_sub(8_i64) as u64);
            l.v69 = ((l.v27 as i64) as u64);
            return Some(if ((l.v68 as i64) > (l.v67 as i64)) { 117 } else { 118 });
        }
        117 => {
            l.v69 = ((l.a3 as i64) as u64);
            return Some(118);
        }
        118 => {
            let _ = (((l.v69 as i64).wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), l.v28);
            l.v8 = ((l.v8 as i64).wrapping_add((if ((l.v68 as i64) > (l.v67 as i64)) { 1_i64 } else { 0_i64 })) as u64);
            return Some(if (0_i64 >= l.v62) { 119 } else { 121 });
        }
        119 => {
            return Some(148);
        }
        _ => None,
    }
}

// split-helper 4/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part3(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(107);
        }
        122 => {
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v87 = (((9_i64.wrapping_mul(l.v28)).wrapping_add(l.v34)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 125 } else { 127 });
        }
        125 => {
            return Some(341);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v41 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 128 } else { 130 });
        }
        128 => {
            return Some(82);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v42 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) < (l.v35 as i64)) { 131 } else { 133 });
        }
        131 => {
            return Some(132);
        }
        132 => {
            let _ = sub_172658(&[(l.v38 as i64), (l.v35 as i64), 0_i64]);
            return Some(133);
        }
        133 => {
            return Some(134);
        }
        134 => {
            let _ = sub_172658(&[(l.v42 as i64), (l.v35 as i64), 0_i64]);
            return Some(135);
        }
        135 => {
            return Some(136);
        }
        136 => {
            l.v87 = (((9_i64.wrapping_mul(l.v28)).wrapping_add(l.v34)) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 137 } else { 139 });
        }
        137 => {
            return Some(341);
        }
        138 => {
            return Some(139);
        }
        139 => {
            l.v41 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 140 } else { 142 });
        }
        140 => {
            return Some(82);
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v42 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) < (l.v35 as i64)) { 143 } else { 145 });
        }
        143 => {
            return Some(144);
        }
        144 => {
            let _ = sub_172658(&[(l.v36 as i64), (l.v35 as i64), 0_i64]);
            return Some(145);
        }
        145 => {
            return Some(134);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(148);
        }
        148 => {
            l.v26 = ((l.v201 as i64) as u64);
            return Some(if ((l.i as i64) == (l.v201 as i64)) { 149 } else { 151 });
        }
        149 => {
            return Some(152);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = (((l.v27 as i64).wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_sub(8_i64)))), l.v28);
            l.v27 = ((l.v27 as i64).wrapping_sub(8_i64) as u64);
            l.v28 = (l.v28 as i64).wrapping_add(1_i64) as i64;
            return Some(23);
        }
        152 => {
            let _ = memcpy(&[l.desta, (l.a3 as i64), (8_i64.wrapping_mul((l.v8 as i64)))]);
            l.v70 = (((l.v201 as i64).wrapping_sub((l.v8 as i64))) as u64);
            l.v24 = ((l.v222 as i64) as u64);
            return Some(if ((l.v201 as i64) != (l.v8 as i64)) { 153 } else { 164 });
        }
        153 => {
            return Some(if ((l.v70 as i64) < 4_i64) { 154 } else { 156 });
        }
        154 => {
            l.v71 = (0_i64 as u64);
            return Some(160);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v71 = (((l.v70 as i64) & -4_i64) as u64);
            l.v72 = (l.v226.wrapping_add((l.v8 as i64)));
            l.v73 = (((l.a3 as i64).wrapping_sub(16_i64)).wrapping_add((8_i64.wrapping_mul((l.v201 as i64)))));
            l.v74 = 0_i64;
            return Some(157);
        }
        157 => {
            l.v75 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v73.wrapping_add(((8_i64.wrapping_mul(l.v74)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v72.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v73.wrapping_add((8_i64.wrapping_mul(l.v74))))]), 78_i64]));
            let _ = (l.v72, (l.v75 as i64));
            l.v74 = (l.v74 as i64).wrapping_sub(4_i64);
            l.v72 = (l.v72 as i64).wrapping_add(2_i64);
            return Some(if ((((l.v70 as i64) & -4_i64).wrapping_neg()) != l.v74) { 157 } else { 158 });
        }
        158 => {
            return Some(if ((l.v70 as i64) != (l.v71 as i64)) { 159 } else { 163 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part4(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_5780b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v76 = (((l.v71 as i64).wrapping_add((l.v8 as i64))) as u64);
            l.v77 = (((l.a3 as i64).wrapping_sub(8_i64)).wrapping_add(((8_i64.wrapping_mul((l.v201 as i64))).wrapping_sub((8_i64.wrapping_mul((l.v71 as i64)))))));
            return Some(161);
        }
        161 => {
            let _ = ((l.desta.wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v201 as i64) != (l.v76 as i64)) { 161 } else { 162 });
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(164);
        }
        164 => {
            return Some(if ((l.v8 as i64) == 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(173);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(if ((l.v201 as i64) < (l.v8 as i64)) { 168 } else { 169 });
        }
        168 => {
            let _ = sub_1724b0(&[48790790_i64, 19_i64, 0_i64]);
            return Some(169);
        }
        169 => {
            l.a5 = ((l.v213 as i64) as i32);
            let _ = sub_5780b0(&[(l.desta.wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), (l.v70 as i64), (l.a3 as i64), (l.a4 as i64), (l.v213 as i64), l.v228, l.a7]);
            l.v15 = ((l.v8 as i64) as u64);
            return Some(if ((l.v8 as i64) < 33_i64) { 170 } else { 172 });
        }
        170 => {
            return Some(293);
        }
        171 => {
            return Some(172);
        }
        172 => {
            return Some(5);
        }
        173 => {
            return Some(if ((l.a4 as i64) < (l.v26 as i64)) { 174 } else { 176 });
        }
        174 => {
            return Some(175);
        }
        175 => {
            let _ = BUG(&[]);
            return Some(176);
        }
        176 => {
            l.v78 = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v26 as i64))))) as u64);
            l.v79 = l.a7;
            l.v80 = (0_i64 as u64);
            l.j = l.a1;
            return Some(177);
        }
        177 => {
            return Some(if true { 178 } else { 276 });
        }
        178 => {
            l.v82 = (0_i64 as u64);
            return Some(if ((l.v24 as i64) >= 3_i64) { 180 } else { 181 });
        }
        179 => {
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            return Some(177);
        }
        180 => {
            l.v82 = (((l.v24 as i64).wrapping_sub(3_i64)) as u64);
            return Some(181);
        }
        181 => {
            l.v83 = (l.a1.wrapping_add((l.v82 as i64)));
            return Some(if (l.j < l.v83) { 182 } else { 242 });
        }
        182 => {
            l.v84 = (9_i64.wrapping_mul((l.a1.wrapping_add(l.v194))));
            l.v85 = l.v79;
            l.v86 = (l.v79.wrapping_add(1_i64));
            l.v87 = ((l.v86.wrapping_add(l.v84)) as u64);
            l.v35 = ((l.v85.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v86.wrapping_add(l.v84)) < (l.v35 as i64)) { 183 } else { 240 });
        }
        183 => {
            l.v88 = ((l.v86.wrapping_add((l.v84.wrapping_add(3_i64)))) as u64);
            return Some(if ((l.v88 as i64) >= (l.v35 as i64)) { 184 } else { 186 });
        }
        184 => {
            return Some(185);
        }
        185 => {
            let _ = sub_172658(&[(l.v88 as i64), (l.v35 as i64), 0_i64]);
            return Some(186);
        }
        186 => {
            l.v89 = ((l.v86.wrapping_add((l.v84.wrapping_add(6_i64)))) as u64);
            return Some(if ((l.v89 as i64) >= (l.v35 as i64)) { 187 } else { 189 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            let _ = sub_172658(&[(l.v89 as i64), (l.v35 as i64), 0_i64]);
            return Some(189);
        }
        189 => {
            l.v90 = (l.v85.wrapping_add(8_i64));
            l.v91 = (((l.v90.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            return Some(190);
        }
        190 => {
            return Some(if true { 191 } else { 239 });
        }
        191 => {
            l.v87 = ((l.v86.wrapping_add((9_i64.wrapping_mul(l.j)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 192 } else { 194 });
        }
        192 => {
            return Some(239);
        }
        193 => {
            return Some(194);
        }
        194 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 195 } else { 197 });
        }
        195 => {
            return Some(185);
        }
        196 => {
            return Some(197);
        }
        197 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 198 } else { 200 });
        }
        198 => {
            return Some(188);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part5(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            l.v92 = (((l.v90.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v93 = (((l.v78 as i64).wrapping_sub(8_i64)) as u64);
            l.v94 = 0_i64;
            return Some(if ((l.v92 as i64) <= (l.v91 as i64)) { 201 } else { 202 });
        }
        201 => {
            l.v93 = ((l.a3 as i64) as u64);
            return Some(202);
        }
        202 => {
            let _ = (((l.v93 as i64).wrapping_add((8_i64.wrapping_mul((l.v80 as i64))))), l.j);
            l.v95 = (l.j.wrapping_add(1_i64));
            l.v87 = ((l.v86.wrapping_add((9_i64.wrapping_mul(l.v95)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 203 } else { 205 });
        }
        203 => {
            return Some(341);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 206 } else { 208 });
        }
        206 => {
            return Some(185);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 209 } else { 211 });
        }
        209 => {
            return Some(188);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v94 = (((((l.v94 as i64) >> 8) << 8) | (((if ((l.v92 as i64) <= (l.v91 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v96 = (l.v94.wrapping_add((l.v80 as i64)));
            l.v97 = (((l.v90.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v98 = (((l.v78 as i64).wrapping_sub(16_i64)) as u64);
            l.v99 = 0_i64;
            return Some(if ((l.v97 as i64) <= (l.v91 as i64)) { 212 } else { 213 });
        }
        212 => {
            l.v98 = ((l.a3 as i64) as u64);
            return Some(213);
        }
        213 => {
            let _ = (((l.v98 as i64).wrapping_add((8_i64.wrapping_mul(l.v96)))), l.v95);
            l.v100 = (l.j.wrapping_add(2_i64));
            l.v87 = ((l.v86.wrapping_add((9_i64.wrapping_mul(l.v100)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 214 } else { 216 });
        }
        214 => {
            return Some(341);
        }
        215 => {
            return Some(216);
        }
        216 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 217 } else { 219 });
        }
        217 => {
            return Some(185);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 220 } else { 222 });
        }
        220 => {
            return Some(188);
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v99 = (((((l.v99 as i64) >> 8) << 8) | (((if ((l.v97 as i64) <= (l.v91 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v101 = (l.v99.wrapping_add(l.v96));
            l.v102 = (((l.v90.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v103 = (((l.v78 as i64).wrapping_sub(24_i64)) as u64);
            l.v104 = 0_i64;
            return Some(if ((l.v102 as i64) <= (l.v91 as i64)) { 223 } else { 224 });
        }
        223 => {
            l.v103 = ((l.a3 as i64) as u64);
            return Some(224);
        }
        224 => {
            let _ = (((l.v103 as i64).wrapping_add((8_i64.wrapping_mul(l.v101)))), l.v100);
            l.v105 = (l.j.wrapping_add(3_i64));
            l.v87 = ((l.v86.wrapping_add((9_i64.wrapping_mul(l.v105)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 225 } else { 227 });
        }
        225 => {
            return Some(341);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 228 } else { 230 });
        }
        228 => {
            return Some(185);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 231 } else { 233 });
        }
        231 => {
            return Some(188);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.v104 = (((((l.v104 as i64) >> 8) << 8) | (((if ((l.v102 as i64) <= (l.v91 as i64)) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v106 = (l.v104.wrapping_add(l.v101));
            l.v107 = (((l.v90.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v90.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v78 = ((l.v78 as i64).wrapping_sub(32_i64) as u64);
            l.v108 = ((l.v78 as i64) as u64);
            return Some(if ((l.v107 as i64) <= (l.v91 as i64)) { 234 } else { 235 });
        }
        234 => {
            l.v108 = ((l.a3 as i64) as u64);
            return Some(235);
        }
        235 => {
            let _ = (((l.v108 as i64).wrapping_add((8_i64.wrapping_mul(l.v106)))), l.v105);
            l.v80 = ((l.v106.wrapping_add((if ((l.v107 as i64) <= (l.v91 as i64)) { 1_i64 } else { 0_i64 }))) as u64);
            l.j = (l.j as i64).wrapping_add(4_i64);
            l.a1 = l.desta;
            return Some(if (l.j >= l.v83) { 236 } else { 238 });
        }
        236 => {
            return Some(243);
        }
        237 => {
            return Some(238);
        }
        238 => {
            return Some(190);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part6(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(341);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            l.v109 = (l.a1.wrapping_add((l.v24 as i64)));
            return Some(if (l.j >= l.v109) { 244 } else { 249 });
        }
        244 => {
            l.v120 = ((l.v24 as i64) as u64);
            l.v118 = ((l.v80 as i64) as u64);
            l.v119 = ((l.v201 as i64) as u64);
            return Some(if ((l.v120 as i64) == (l.v201 as i64)) { 245 } else { 247 });
        }
        245 => {
            return Some(276);
        }
        246 => {
            return Some(247);
        }
        247 => {
            return Some(275);
        }
        248 => {
            return Some(249);
        }
        249 => {
            l.v110 = l.v79;
            l.v111 = (9_i64.wrapping_mul((l.a1.wrapping_add(l.v194))));
            l.v112 = (l.v79.wrapping_add(1_i64));
            l.v87 = ((l.v112.wrapping_add(l.v111)) as u64);
            l.v35 = ((l.v110.wrapping_add(16_i64)) as u64);
            return Some(if ((l.v112.wrapping_add(l.v111)) >= (l.v35 as i64)) { 250 } else { 252 });
        }
        250 => {
            return Some(341);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v88 = ((l.v112.wrapping_add((l.v111.wrapping_add(3_i64)))) as u64);
            return Some(if ((l.v88 as i64) >= (l.v35 as i64)) { 253 } else { 255 });
        }
        253 => {
            return Some(185);
        }
        254 => {
            return Some(255);
        }
        255 => {
            l.v89 = ((l.v112.wrapping_add((l.v111.wrapping_add(6_i64)))) as u64);
            return Some(if ((l.v89 as i64) >= (l.v35 as i64)) { 256 } else { 258 });
        }
        256 => {
            return Some(188);
        }
        257 => {
            return Some(258);
        }
        258 => {
            l.v113 = ((l.v24 as i64) as u64);
            l.v114 = (l.v110.wrapping_add(8_i64));
            l.v115 = (((l.v114.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v114.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v114.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            return Some(259);
        }
        259 => {
            l.v87 = ((l.v112.wrapping_add((9_i64.wrapping_mul(l.j)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 260 } else { 262 });
        }
        260 => {
            return Some(341);
        }
        261 => {
            return Some(262);
        }
        262 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 263 } else { 265 });
        }
        263 => {
            return Some(185);
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 266 } else { 268 });
        }
        266 => {
            return Some(188);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v116 = (((l.v114.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v114.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v114.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            l.v78 = ((l.v78 as i64).wrapping_sub(8_i64) as u64);
            l.v117 = ((l.v78 as i64) as u64);
            return Some(if ((l.v116 as i64) <= (l.v115 as i64)) { 269 } else { 270 });
        }
        269 => {
            l.v117 = ((l.a3 as i64) as u64);
            return Some(270);
        }
        270 => {
            let _ = (((l.v117 as i64).wrapping_add((8_i64.wrapping_mul((l.v80 as i64))))), l.j);
            l.v118 = (((l.v80 as i64).wrapping_add((if ((l.v116 as i64) <= (l.v115 as i64)) { 1_i64 } else { 0_i64 }))) as u64);
            l.j = (l.j as i64).wrapping_add(1_i64) as i64;
            l.v80 = ((l.v118 as i64) as u64);
            return Some(if (l.j < l.v109) { 259 } else { 271 });
        }
        271 => {
            l.v119 = ((l.v201 as i64) as u64);
            return Some(if ((l.v113 as i64) == (l.v201 as i64)) { 272 } else { 274 });
        }
        272 => {
            return Some(276);
        }
        273 => {
            return Some(274);
        }
        274 => {
            return Some(275);
        }
        275 => {
            l.v78 = ((l.v78 as i64).wrapping_sub(8_i64) as u64);
            let _ = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v118 as i64))))), l.j);
            l.v80 = (((l.v118 as i64).wrapping_add(1_i64)) as u64);
            l.v24 = ((l.v119 as i64) as u64);
            return Some(177);
        }
        276 => {
            let _ = memcpy(&[l.a1, (l.a3 as i64), (8_i64.wrapping_mul((l.v118 as i64)))]);
            l.v8 = (((l.v119 as i64).wrapping_sub((l.v118 as i64))) as u64);
            return Some(if ((l.v119 as i64) == (l.v118 as i64)) { 277 } else { 279 });
        }
        277 => {
            return None;
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if ((l.v8 as i64) < 4_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part7(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172550 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5793b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            l.v121 = (0_i64 as u64);
            return Some(286);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v121 = (((l.v8 as i64) & -4_i64) as u64);
            l.v122 = (l.a1.wrapping_add(((l.v118 as i64).wrapping_add(2_i64))));
            l.v123 = (((l.a3 as i64).wrapping_sub(16_i64)).wrapping_add((8_i64.wrapping_mul((l.v119 as i64)))));
            l.v124 = 0_i64;
            return Some(283);
        }
        283 => {
            l.v125 = (_mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v123.wrapping_add(((8_i64.wrapping_mul(l.v124)).wrapping_sub(16_i64))))]), 78_i64]) as i128);
            let _ = ((l.v122.wrapping_add(-1_i64)), _mm_shuffle_epi32(&[_mm_loadu_si128(&[(l.v123.wrapping_add((8_i64.wrapping_mul(l.v124))))]), 78_i64]));
            let _ = (l.v122, (l.v125 as i64));
            l.v124 = (l.v124 as i64).wrapping_sub(4_i64);
            l.v122 = (l.v122 as i64).wrapping_add(2_i64);
            return Some(if ((((l.v8 as i64) & -4_i64).wrapping_neg()) != l.v124) { 283 } else { 284 });
        }
        284 => {
            return Some(if ((l.v8 as i64) != (l.v121 as i64)) { 285 } else { 289 });
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.v126 = ((l.v121 as i64).wrapping_add((l.v118 as i64)));
            l.v127 = (((l.a3 as i64).wrapping_sub((8_i64.wrapping_sub((8_i64.wrapping_mul((l.v121 as i64))))))).wrapping_add((8_i64.wrapping_mul((l.v119 as i64)))));
            return Some(287);
        }
        287 => {
            let _ = ((l.a1.wrapping_add(0_i64)), 0_i64);
            return Some(if ((l.v119 as i64) != l.v126) { 287 } else { 288 });
        }
        288 => {
            return Some(289);
        }
        289 => {
            return Some(if ((l.v119 as i64) < (l.v118 as i64)) { 290 } else { 291 });
        }
        290 => {
            let _ = sub_172550(&[(l.v118 as i64), (l.v119 as i64), (l.v119 as i64), 0_i64]);
            return Some(291);
        }
        291 => {
            l.a1 = (l.a1 as i64).wrapping_add((l.v118 as i64));
            l.a6 = 0_i64;
            l.a5 = ((l.v213 as i64) as i32);
            return Some(if ((l.v8 as i64) >= 33_i64) { 4 } else { 292 });
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(if ((l.v8 as i64) >= 2_i64) { 294 } else { 435 });
        }
        294 => {
            l.v10 = l.a7;
            l.v11 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.dest = l.a1;
            l.v12 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v193 = l.a7;
            return Some(if ((l.v8 as i64) > 15_i64) { 295 } else { 342 });
        }
        295 => {
            let _ = sub_5793b0(&[l.a1, (l.a3 as i64), ((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v8 as i64))))), l.v10]);
            let _ = sub_5793b0(&[(l.a1.wrapping_add((l.v11 as i64))), ((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v11 as i64))))), ((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_add(64_i64)))), l.v10]);
            l.v13 = (8_i64 as u64);
            return Some(if ((l.v11 as i64) <= 8_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(374);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v155 = l.v193;
            l.v156 = (l.v193.wrapping_add(1_i64));
            l.v157 = (l.v155.wrapping_add(8_i64));
            l.v35 = ((l.v155.wrapping_add(16_i64)) as u64);
            l.v158 = (8_i64.wrapping_mul((l.v13 as i64)));
            l.v159 = ((l.v13 as i64) as u64);
            return Some(300);
        }
        300 => {
            return Some(if true { 301 } else { 340 });
        }
        301 => {
            l.v161 = (l.a1.wrapping_add((l.v159 as i64)));
            let _ = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v159 as i64))))), l.v161);
            l.v87 = ((l.v156.wrapping_add((9_i64.wrapping_mul(l.v161)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 302 } else { 304 });
        }
        302 => {
            return Some(340);
        }
        303 => {
            return Some(304);
        }
        304 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 305 } else { 307 });
        }
        305 => {
            return Some(185);
        }
        306 => {
            return Some(307);
        }
        307 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 308 } else { 310 });
        }
        308 => {
            return Some(188);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v162 = ((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v159 as i64))).wrapping_sub(8_i64))));
            l.v36 = ((l.v156.wrapping_add((9_i64.wrapping_mul(l.v162)))) as u64);
            return Some(if ((l.v36 as i64) >= (l.v35 as i64)) { 311 } else { 313 });
        }
        311 => {
            return Some(144);
        }
        312 => {
            return Some(313);
        }
        313 => {
            l.v37 = (((l.v36 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 314 } else { 316 });
        }
        314 => {
            return Some(94);
        }
        315 => {
            return Some(316);
        }
        316 => {
            l.v38 = (((l.v36 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 317 } else { 319 });
        }
        317 => {
            return Some(132);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v163 = (((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add(((l.v157.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            return Some(if (((l.v157.wrapping_add((8_i64.wrapping_mul((l.v36 as i64))))).wrapping_add(((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(48_i64)))))))) > (l.v163 as i64)) { 320 } else { 336 });
        }
        _ => None,
    }
}

// split-helper 9/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part8(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v164 = l.v158;
            return Some(321);
        }
        321 => {
            let _ = (((l.a3 as i64).wrapping_add(l.v164)), l.v162);
            return Some(if (l.v164 == 8_i64) { 322 } else { 324 });
        }
        322 => {
            l.v160 = (l.a3 as i64);
            return Some(335);
        }
        323 => {
            return Some(324);
        }
        324 => {
            l.v162 = ((l.a3 as i64).wrapping_add((l.v164.wrapping_sub(16_i64))));
            l.v87 = ((l.v156.wrapping_add((9_i64.wrapping_mul(l.v162)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 325 } else { 327 });
        }
        325 => {
            return Some(341);
        }
        326 => {
            return Some(327);
        }
        327 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 328 } else { 330 });
        }
        328 => {
            return Some(185);
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 331 } else { 333 });
        }
        331 => {
            return Some(188);
        }
        332 => {
            return Some(333);
        }
        333 => {
            l.v164 = (l.v164 as i64).wrapping_sub(8_i64);
            return Some(if (((l.v157.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v157.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) > (l.v163 as i64)) { 321 } else { 334 });
        }
        334 => {
            l.v160 = ((l.a3 as i64).wrapping_add(l.v164));
            return Some(335);
        }
        335 => {
            let _ = (l.v160, l.v161);
            return Some(336);
        }
        336 => {
            l.v159 = (l.v159 as i64).wrapping_add(1_i64) as u64;
            l.v158 = (l.v158 as i64).wrapping_add(8_i64);
            l.v11 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            return Some(if ((l.v159 as i64) == (l.v12 as i64)) { 337 } else { 339 });
        }
        337 => {
            return Some(374);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(300);
        }
        340 => {
            return Some(341);
        }
        341 => {
            let _ = sub_172658(&[(l.v87 as i64), (l.v35 as i64), 0_i64]);
            return Some(342);
        }
        342 => {
            return Some(if ((l.v8 as i64) <= 7_i64) { 343 } else { 348 });
        }
        343 => {
            let _ = ((l.a3 as i64), l.a1);
            let _ = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v11 as i64))))), (l.a1.wrapping_add((l.v11 as i64))));
            l.v13 = (1_i64 as u64);
            return Some(if ((l.v11 as i64) <= 1_i64) { 344 } else { 346 });
        }
        344 => {
            return Some(374);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(299);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v128 = (sub_577ff0(&[l.v10, (l.a1.wrapping_add(1_i64)), l.a1]) != 0_i64);
            l.v129 = (sub_577ff0(&[l.v10, (l.dest.wrapping_add(3_i64)), (l.dest.wrapping_add(2_i64))]) != 0_i64);
            l.v209 = ((l.v128 as i64) != 0_i64);
            l.v130 = (if (l.v128 as i64) == 0_i64 { 1_i64 } else { 0_i64 });
            l.v196 = ((l.v129 as i64).wrapping_add(2_i64));
            l.v131 = ((l.v129 as i64) ^ 3_i64);
            l.v202 = (l.dest.wrapping_add(l.v196));
            l.v214 = (l.dest.wrapping_add((l.v128 as i64)));
            l.v218 = (sub_577ff0(&[l.v193, l.v202, l.v214]) != 0_i64);
            l.v132 = (l.dest.wrapping_add(l.v131));
            l.v223 = (l.dest.wrapping_add(l.v130));
            l.v133 = (sub_577ff0(&[l.v193, l.v132, l.v223]) != 0_i64);
            l.v134 = l.v196;
            return Some(if ((l.v218 as i64) != 0_i64) { 349 } else { 350 });
        }
        349 => {
            l.v134 = l.v130;
            return Some(350);
        }
        350 => {
            return Some(if ((l.v133 as i64) != 0_i64) { 351 } else { 352 });
        }
        351 => {
            l.v130 = l.v196;
            l.v134 = l.v131;
            l.v132 = l.v223;
            return Some(352);
        }
        352 => {
            l.v197 = l.v132;
            l.v135 = (l.dest.wrapping_add(l.v134));
            return Some(if ((l.v218 as i64) != 0_i64) { 353 } else { 354 });
        }
        353 => {
            l.v130 = (l.v209 as i64);
            return Some(354);
        }
        354 => {
            l.v136 = (l.dest.wrapping_add(l.v130));
            l.v137 = l.v214;
            return Some(if ((l.v218 as i64) != 0_i64) { 355 } else { 356 });
        }
        355 => {
            l.v137 = l.v202;
            return Some(356);
        }
        356 => {
            l.v138 = (sub_577ff0(&[l.v193, (l.dest.wrapping_add(l.v134)), l.v136]) != 0_i64);
            let _ = ((l.a3 as i64), l.v137);
            l.v139 = ((if (l.v138 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v140 = l.v136;
            return Some(if (!((l.v139 as i64) != 0_i64)) { 357 } else { 358 });
        }
        357 => {
            l.v140 = l.v135;
            return Some(358);
        }
        358 => {
            let _ = (((l.a3 as i64).wrapping_add(8_i64)), l.v140);
            return Some(if (!((l.v139 as i64) != 0_i64)) { 359 } else { 360 });
        }
        359 => {
            l.v135 = l.v136;
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part9(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = (((l.a3 as i64).wrapping_add(16_i64)), l.v135);
            let _ = (((l.a3 as i64).wrapping_add(24_i64)), l.v197);
            l.v141 = (l.dest.wrapping_add((l.v12 as i64)));
            l.v142 = (sub_577ff0(&[l.v193, (l.v141.wrapping_add(1_i64)), l.v141]) != 0_i64);
            l.v143 = (sub_577ff0(&[l.v193, (l.v141.wrapping_add(3_i64)), (l.v141.wrapping_add(2_i64))]) != 0_i64);
            let _ = (0_i64, (l.v142 as i64));
            l.v144 = (if (l.v142 as i64) == 0_i64 { 1_i64 } else { 0_i64 });
            l.v198 = ((l.v143 as i64).wrapping_add(2_i64));
            l.v145 = ((l.v143 as i64) ^ 3_i64);
            l.v210 = (l.v141.wrapping_add(l.v198));
            l.v203 = (l.v141.wrapping_add(0_i64));
            l.v227 = (sub_577ff0(&[l.v193, l.v210, l.v203]) != 0_i64);
            l.v146 = l.v141;
            l.v224 = l.v141;
            l.v147 = (l.v141.wrapping_add(l.v145));
            l.v219 = (l.v146.wrapping_add(l.v144));
            l.v148 = (sub_577ff0(&[l.v193, l.v147, l.v219]) != 0_i64);
            l.v149 = l.v198;
            return Some(if ((l.v227 as i64) != 0_i64) { 361 } else { 362 });
        }
        361 => {
            l.v149 = l.v144;
            return Some(362);
        }
        362 => {
            return Some(if ((l.v148 as i64) != 0_i64) { 363 } else { 364 });
        }
        363 => {
            l.v144 = l.v198;
            l.v149 = l.v145;
            l.v147 = l.v219;
            return Some(364);
        }
        364 => {
            l.v199 = l.v147;
            l.v150 = (l.v224.wrapping_add(l.v149));
            return Some(if ((l.v227 as i64) != 0_i64) { 365 } else { 366 });
        }
        365 => {
            l.v144 = 0_i64;
            return Some(366);
        }
        366 => {
            l.v11 = (((l.v8 as i64).wrapping_shr((1_i64 as u32))) as u64);
            l.v151 = (l.v224.wrapping_add(l.v144));
            l.v152 = l.v203;
            return Some(if ((l.v227 as i64) != 0_i64) { 367 } else { 368 });
        }
        367 => {
            l.v152 = l.v210;
            return Some(368);
        }
        368 => {
            l.v204 = l.v152;
            l.v153 = (sub_577ff0(&[l.v193, l.v150, l.v151]) != 0_i64);
            let _ = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v12 as i64))))), l.v204);
            l.v139 = ((if (l.v153 as i64) == 0_i64 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v154 = l.v151;
            return Some(if (!((l.v139 as i64) != 0_i64)) { 369 } else { 370 });
        }
        369 => {
            l.v154 = l.v150;
            l.v150 = l.v151;
            return Some(370);
        }
        370 => {
            l.a1 = l.dest;
            let _ = (((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v12 as i64))).wrapping_add(8_i64)))), l.v154);
            let _ = (((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v12 as i64))).wrapping_add(16_i64)))), l.v150);
            let _ = (((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v12 as i64))).wrapping_add(24_i64)))), l.v199);
            l.v13 = (4_i64 as u64);
            return Some(if ((l.v12 as i64) > 4_i64) { 371 } else { 373 });
        }
        371 => {
            return Some(299);
        }
        372 => {
            return Some(373);
        }
        373 => {
            return Some(374);
        }
        374 => {
            l.v165 = (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v11 as i64))))) as u64);
            return Some(if ((l.v13 as i64) < ((l.v8 as i64).wrapping_sub((l.v11 as i64)))) { 375 } else { 413 });
        }
        375 => {
            l.v205 = (l.a1.wrapping_add((l.v11 as i64)));
            l.v166 = l.v193;
            l.v167 = (l.v193.wrapping_add(1_i64));
            l.v168 = (l.v166.wrapping_add(8_i64));
            l.v35 = ((l.v166.wrapping_add(16_i64)) as u64);
            l.v169 = (8_i64.wrapping_mul((l.v13 as i64)));
            return Some(376);
        }
        376 => {
            l.v171 = (l.v205.wrapping_add((l.v13 as i64)));
            let _ = (((l.v165 as i64).wrapping_add((8_i64.wrapping_mul((l.v13 as i64))))), l.v171);
            l.v87 = ((l.v167.wrapping_add((9_i64.wrapping_mul(l.v171)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 377 } else { 379 });
        }
        377 => {
            return Some(341);
        }
        378 => {
            return Some(379);
        }
        379 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 380 } else { 382 });
        }
        380 => {
            return Some(185);
        }
        381 => {
            return Some(382);
        }
        382 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 383 } else { 385 });
        }
        383 => {
            return Some(188);
        }
        384 => {
            return Some(385);
        }
        385 => {
            l.v172 = ((l.v165 as i64).wrapping_add(((8_i64.wrapping_mul((l.v13 as i64))).wrapping_sub(8_i64))));
            l.v36 = ((l.v167.wrapping_add((9_i64.wrapping_mul(l.v172)))) as u64);
            return Some(if ((l.v36 as i64) >= (l.v35 as i64)) { 386 } else { 388 });
        }
        386 => {
            return Some(144);
        }
        387 => {
            return Some(388);
        }
        388 => {
            l.v37 = (((l.v36 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 389 } else { 391 });
        }
        389 => {
            return Some(94);
        }
        390 => {
            return Some(391);
        }
        391 => {
            l.v38 = (((l.v36 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v36 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 392 } else { 394 });
        }
        392 => {
            return Some(132);
        }
        393 => {
            return Some(394);
        }
        394 => {
            l.v173 = (((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add(((l.v168.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) as f64);
            return Some(if (((l.v168.wrapping_add((8_i64.wrapping_mul((l.v36 as i64))))).wrapping_add(((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v36 as i64))).wrapping_add(48_i64)))))))) > (l.v173 as i64)) { 395 } else { 411 });
        }
        395 => {
            l.v174 = l.v169;
            return Some(396);
        }
        396 => {
            let _ = (((l.v165 as i64).wrapping_add(l.v174)), l.v172);
            return Some(if (l.v174 == 8_i64) { 397 } else { 399 });
        }
        397 => {
            l.v170 = ((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v11 as i64)))));
            return Some(410);
        }
        398 => {
            return Some(399);
        }
        399 => {
            l.v172 = ((l.v165 as i64).wrapping_add((l.v174.wrapping_sub(16_i64))));
            l.v87 = ((l.v167.wrapping_add((9_i64.wrapping_mul(l.v172)))) as u64);
            return Some(if ((l.v87 as i64) >= (l.v35 as i64)) { 400 } else { 402 });
        }
        _ => None,
    }
}

// split-helper 11/11 | addr=0x5780b0 | source=crates/kr-airig/src/lib.rs:511 | blocks=400..436
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_5780b0_part10(l: &mut Locals5780B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            return Some(341);
        }
        401 => {
            return Some(402);
        }
        402 => {
            l.v88 = (((l.v87 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(3_i64)) >= (l.v35 as i64)) { 403 } else { 405 });
        }
        403 => {
            return Some(185);
        }
        404 => {
            return Some(405);
        }
        405 => {
            l.v89 = (((l.v87 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v87 as i64).wrapping_add(6_i64)) >= (l.v35 as i64)) { 406 } else { 408 });
        }
        406 => {
            return Some(188);
        }
        407 => {
            return Some(408);
        }
        408 => {
            l.v174 = (l.v174 as i64).wrapping_sub(8_i64);
            return Some(if (((l.v168.wrapping_add((8_i64.wrapping_mul((l.v87 as i64))))).wrapping_add(((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(24_i64)))).wrapping_add((l.v168.wrapping_add(((8_i64.wrapping_mul((l.v87 as i64))).wrapping_add(48_i64)))))))) > (l.v173 as i64)) { 396 } else { 409 });
        }
        409 => {
            l.v170 = ((l.v165 as i64).wrapping_add(l.v174));
            return Some(410);
        }
        410 => {
            let _ = (l.v170, l.v171);
            return Some(411);
        }
        411 => {
            l.v13 = (l.v13 as i64).wrapping_add(1_i64) as u64;
            l.v169 = (l.v169 as i64).wrapping_add(8_i64);
            l.a1 = l.dest;
            return Some(if ((l.v13 as i64) != ((l.v8 as i64).wrapping_sub((l.v11 as i64)))) { 376 } else { 412 });
        }
        412 => {
            return Some(413);
        }
        413 => {
            l.v211 = ((l.a3 as i64).wrapping_add(((8_i64.wrapping_mul((l.v8 as i64))).wrapping_sub(8_i64))));
            l.v175 = ((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((l.v11 as i64)))));
            l.v216 = ((l.v165 as i64).wrapping_sub(8_i64));
            l.v225 = (l.a1.wrapping_add(((l.v8 as i64).wrapping_sub(1_i64))));
            l.v220 = ((l.v11 as i64).wrapping_neg());
            l.v176 = 0_i64;
            l.v177 = l.a1;
            return Some(414);
        }
        414 => {
            l.v206 = l.v176;
            l.v178 = l.v175;
            l.v179 = (l.a3 as i64);
            l.v180 = (sub_577ff0(&[l.v193, l.v175, (l.a3 as i64)]) != 0_i64);
            return Some(if ((l.v180 as i64) != 0_i64) { 415 } else { 416 });
        }
        415 => {
            l.v179 = l.v178;
            return Some(416);
        }
        416 => {
            let _ = (l.v177, l.v179);
            l.v200 = (l.v175.wrapping_add((l.v180 as i64)));
            l.a3 = ((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((if (l.v180 as i64) == 0_i64 { 1_i64 } else { 0_i64 })))) as u64);
            l.destb = (l.v177.wrapping_add(1_i64));
            l.v181 = l.v211;
            l.v182 = l.v216;
            l.v183 = (sub_577ff0(&[l.v193, l.v211, l.v216]) != 0_i64);
            return Some(if ((l.v183 as i64) != 0_i64) { 417 } else { 418 });
        }
        417 => {
            l.v181 = l.v182;
            return Some(418);
        }
        418 => {
            let _ = ((l.v225.wrapping_add(l.v206)), l.v181);
            let _ = (0_i64, (l.v183 as i64));
            l.v211 = (l.v211.wrapping_add((0_i64.wrapping_sub(1_i64))));
            l.v177 = (l.v177 as i64).wrapping_add(1_i64) as i64;
            l.v216 = (l.v216.wrapping_sub((0_i64.wrapping_mul(8_i64))));
            l.v175 = l.v200;
            l.v176 = (l.v206.wrapping_sub(1_i64));
            return Some(if (l.v220 != (l.v206.wrapping_sub(1_i64))) { 414 } else { 419 });
        }
        419 => {
            l.v185 = l.v200;
            l.v186 = (l.v216.wrapping_add(1_i64));
            l.v187 = (l.v211.wrapping_add(1_i64));
            return Some(if (((l.v8 as i64) & 1_i64) == 0_i64) { 420 } else { 425 });
        }
        420 => {
            l.v188 = ((if (l.v200 != l.v187) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.a3 as i64) == l.v186) { 421 } else { 423 });
        }
        421 => {
            return Some(431);
        }
        422 => {
            return Some(423);
        }
        423 => {
            return Some(424);
        }
        424 => {
            let _ = sub_172910(&[l.v186, l.v185]);
            return Some(425);
        }
        425 => {
            l.v189 = l.v200;
            return Some(if ((l.a3 as i64) < l.v186) { 426 } else { 427 });
        }
        426 => {
            l.v189 = (l.a3 as i64);
            return Some(427);
        }
        427 => {
            let _ = (l.destb, l.v189);
            l.v185 = (l.v200.wrapping_add((if ((l.a3 as i64) >= l.v186) { 1_i64 } else { 0_i64 })));
            l.v188 = ((if (l.v185 != l.v187) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (((l.a3 as i64).wrapping_add((8_i64.wrapping_mul((if ((l.a3 as i64) < l.v186) { 1_i64 } else { 0_i64 }))))) != l.v186) { 428 } else { 430 });
        }
        428 => {
            return Some(424);
        }
        429 => {
            return Some(430);
        }
        430 => {
            return Some(431);
        }
        431 => {
            return Some(if ((l.v188 as i64) != 0_i64) { 432 } else { 434 });
        }
        432 => {
            return Some(424);
        }
        433 => {
            return Some(434);
        }
        434 => {
            return Some(435);
        }
        435 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x5780b0 | size=4859B | source=crates/kr-airig/src/lib.rs:511
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:511 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5780b0(mut a1: i64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: i32, mut a6: i64, mut a7: i64) {
    let mut l = Locals5780B0 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        dest: 0_i64,
        desta: 0_i64,
        destb: 0_i64,
        i: 0_u64,
        j: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0.0_f64,
        v103: 0_u64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0.0_f64,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_u64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0.0_f64,
        v116: 0.0_f64,
        v117: 0_u64,
        v118: 0_u64,
        v119: 0_u64,
        v12: 0_u64,
        v120: 0_u64,
        v121: 0_u64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i128,
        v126: 0_i64,
        v127: 0_i64,
        v128: false,
        v129: false,
        v13: 0_u64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: false,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v138: false,
        v139: false,
        v140: 0_i64,
        v141: 0_i64,
        v142: false,
        v143: false,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: false,
        v149: 0_i64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: false,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_u64,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0.0_f64,
        v164: 0_i64,
        v165: 0_u64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0.0_f64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: false,
        v181: 0_i64,
        v182: 0_i64,
        v183: false,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: false,
        v189: 0_i64,
        v19: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i64,
        v199: 0_i64,
        v20: 0_i8,
        v200: 0_i64,
        v201: 0_u64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_i64,
        v205: 0_i64,
        v206: 0_i64,
        v207: 0_i64,
        v208: 0_i64,
        v209: false,
        v21: 0_i64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i32,
        v213: 0_i32,
        v214: 0_i64,
        v216: 0_i64,
        v218: false,
        v219: 0_i64,
        v22: 0_i8,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_u64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_i64,
        v227: false,
        v228: 0_i64,
        v23: 0_i64,
        v24: 0_u64,
        v25: 0_i64,
        v26: 0_u64,
        v27: 0_u64,
        v28: 0_i64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_u64,
        v37: 0_u64,
        v38: 0_u64,
        v39: 0_i64,
        v40: 0_u64,
        v41: 0_u64,
        v42: 0_u64,
        v43: 0.0_f64,
        v44: 0.0_f64,
        v45: 0_u64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_u64,
        v49: 0_i64,
        v50: 0.0_f64,
        v51: 0_u64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0.0_f64,
        v56: 0_u64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v60: 0.0_f64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_u64,
        v67: 0.0_f64,
        v68: 0.0_f64,
        v69: 0_u64,
        v70: 0_u64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i128,
        v76: 0_u64,
        v77: 0_i64,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_u64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_u64,
        v88: 0_u64,
        v89: 0_u64,
        v90: 0_i64,
        v91: 0.0_f64,
        v92: 0.0_f64,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0.0_f64,
        v98: 0_u64,
        v99: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_5780b0_part0(&mut l, _pc),
            1 => sub_5780b0_part1(&mut l, _pc),
            2 => sub_5780b0_part2(&mut l, _pc),
            3 => sub_5780b0_part3(&mut l, _pc),
            4 => sub_5780b0_part4(&mut l, _pc),
            5 => sub_5780b0_part5(&mut l, _pc),
            6 => sub_5780b0_part6(&mut l, _pc),
            7 => sub_5780b0_part7(&mut l, _pc),
            8 => sub_5780b0_part8(&mut l, _pc),
            9 => sub_5780b0_part9(&mut l, _pc),
            10 => sub_5780b0_part10(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x57c2d0 | size=337B | source=crates/kr-airig/src/lib.rs:511
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57c2d0(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v19: u64 = 0_u64;
    let mut v20: u64 = 0_u64;
    let mut v21: u64 = 0_u64;
    let mut v22: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_577ff0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = (a1.wrapping_add(a2));
                result = (a1.wrapping_add(1_i64));
                v7 = 8_i64;
                v8 = a1;
                _pc = 1;
            }
            1 => {
                v10 = result;
                _pc = if (sub_577ff0(&[a3, (v8.wrapping_add(1_i64)), v8]) != 0_i64) { 2 } else { 25 };
            }
            2 => {
                v11 = v8;
                v12 = (v8.wrapping_add(1_i64));
                v13 = (9_i64.wrapping_mul(v12));
                v14 = v7;
                _pc = 3;
            }
            3 => {
                let _ = ((a1.wrapping_add(v14)), v11);
                _pc = if (v14 == 8_i64) { 4 } else { 6 };
            }
            4 => {
                v9 = a1;
                _pc = 24;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v15 = a3;
                v16 = (a3.wrapping_add(1_i64));
                v17 = (v16.wrapping_add(v13));
                v18 = ((v15.wrapping_add(16_i64)) as u64);
                _pc = if ((v16.wrapping_add(v13)) >= (v18 as i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_172658(&[(v16.wrapping_add(v13)), (v18 as i64), 0_i64]);
                _pc = 8;
            }
            8 => {
                v19 = ((v17.wrapping_add(3_i64)) as u64);
                _pc = if ((v17.wrapping_add(3_i64)) >= (v18 as i64)) { 9 } else { 11 };
            }
            9 => {
                _pc = 18;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v20 = ((v17.wrapping_add(6_i64)) as u64);
                _pc = if ((v17.wrapping_add(6_i64)) >= (v18 as i64)) { 12 } else { 14 };
            }
            12 => {
                _pc = 21;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                v11 = (a1.wrapping_add((v14.wrapping_sub(16_i64))));
                v21 = (((9_i64.wrapping_mul(v11)).wrapping_add(v16)) as u64);
                _pc = if ((v21 as i64) >= (v18 as i64)) { 15 } else { 16 };
            }
            15 => {
                let _ = sub_172658(&[(v21 as i64), (v18 as i64), 0_i64]);
                _pc = 16;
            }
            16 => {
                v19 = (((v21 as i64).wrapping_add(3_i64)) as u64);
                _pc = if (((v21 as i64).wrapping_add(3_i64)) >= (v18 as i64)) { 17 } else { 19 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                let _ = sub_172658(&[(v19 as i64), (v18 as i64), 0_i64]);
                _pc = 19;
            }
            19 => {
                v20 = (((v21 as i64).wrapping_add(6_i64)) as u64);
                _pc = if (((v21 as i64).wrapping_add(6_i64)) >= (v18 as i64)) { 20 } else { 22 };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                let _ = sub_172658(&[(v20 as i64), (v18 as i64), 0_i64]);
                _pc = 22;
            }
            22 => {
                v22 = (v15.wrapping_add(8_i64));
                v14 = (v14 as i64).wrapping_sub(8_i64);
                _pc = if (((v22.wrapping_add((8_i64.wrapping_mul((v21 as i64))))).wrapping_add(((v22.wrapping_add(((8_i64.wrapping_mul((v21 as i64))).wrapping_add(24_i64)))).wrapping_add((v22.wrapping_add(((8_i64.wrapping_mul((v21 as i64))).wrapping_add(48_i64)))))))) > ((v22.wrapping_add(((8_i64.wrapping_mul(v17)).wrapping_add(24_i64)))).wrapping_add(((v22.wrapping_add((8_i64.wrapping_mul(v17)))).wrapping_add((v22.wrapping_add(((8_i64.wrapping_mul(v17)).wrapping_add(48_i64))))))))) { 3 } else { 23 };
            }
            23 => {
                v9 = (a1.wrapping_add(v14));
                _pc = 24;
            }
            24 => {
                let _ = (v9, v12);
                _pc = 25;
            }
            25 => {
                result = (v10.wrapping_add(1_i64));
                v7 = (v7 as i64).wrapping_add(8_i64);
                v8 = v10;
                _pc = if ((v10.wrapping_add(1_i64)) != v5) { 1 } else { 26 };
            }
            26 => {
                return result;
            }
            27 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// split-locals | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=2152 | chunks=54
#[allow(dead_code)]
struct Locals57E690 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i64,
    a5: i32,
    dest: i64,
    i: i64,
    n: u128,
    ptr: i64,
    si128: i128,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: f64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: u64,
    v109: u64,
    v11: i64,
    v110: i64,
    v111: i32,
    v112: i8,
    v113: i64,
    v114: u64,
    v115: i64,
    v116: f64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: u64,
    v122: u64,
    v123: i64,
    v124: i32,
    v125: i8,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: u64,
    v135: u64,
    v136: i64,
    v137: i32,
    v138: i8,
    v139: bool,
    v14: i64,
    v140: f64,
    v141: i64,
    v142: i64,
    v143: f64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: u64,
    v149: u64,
    v15: u64,
    v150: i64,
    v151: i32,
    v152: i8,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: u64,
    v161: u64,
    v162: i64,
    v163: i32,
    v164: i8,
    v165: i64,
    v166: i64,
    v167: i64,
    v168: i64,
    v169: i8,
    v17: u64,
    v170: i64,
    v171: i64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: i64,
    v176: u64,
    v177: u64,
    v178: i64,
    v179: i32,
    v18: u64,
    v180: i8,
    v181: i64,
    v182: i64,
    v183: i64,
    v184: i64,
    v185: i64,
    v186: i64,
    v187: i64,
    v188: i64,
    v189: u64,
    v19: i32,
    v190: u64,
    v191: i64,
    v192: i32,
    v193: i8,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: u64,
    v199: i128,
    v20: i64,
    v200: f64,
    v201: i64,
    v202: u64,
    v203: f64,
    v204: u64,
    v205: u64,
    v206: f32,
    v207: f32,
    v208: f32,
    v209: f32,
    v21: i64,
    v210: f32,
    v211: u64,
    v212: u64,
    v213: u64,
    v214: i64,
    v215: u64,
    v216: f32,
    v217: f64,
    v218: f32,
    v219: f32,
    v22: i64,
    v220: f32,
    v221: f32,
    v222: i64,
    v223: i64,
    v224: u64,
    v226: u64,
    v227: i128,
    v228: i128,
    v229: i128,
    v23: i64,
    v230: i64,
    v231: u64,
    v232: i128,
    v234: i64,
    v235: i64,
    v236: i64,
    v239: i8,
    v24: u64,
    v240: i64,
    v241: i64,
    v242: i64,
    v243: i64,
    v244: i64,
    v245: i64,
    v246: i64,
    v247: i64,
    v248: i64,
    v249: i64,
    v25: i64,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: u64,
    v26: i64,
    v260: u64,
    v261: i64,
    v262: i32,
    v263: i8,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v274: i64,
    v275: i32,
    v276: i128,
    v277: u64,
    v278: i64,
    v279: i64,
    v28: i64,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: u64,
    v288: u64,
    v289: i64,
    v29: u64,
    v290: i32,
    v291: i8,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i64,
    v296: i64,
    v297: u64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: i64,
    v302: i64,
    v304: i64,
    v305: i32,
    v307: u64,
    v308: i64,
    v309: u64,
    v31: i64,
    v310: i64,
    v311: u64,
    v312: i64,
    v313: u64,
    v315: i64,
    v317: i8,
    v318: i128,
    v319: u64,
    v32: i64,
    v320: i64,
    v321: i64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i64,
    v326: i64,
    v327: i64,
    v329: i64,
    v33: u64,
    v330: i64,
    v331: u64,
    v333: i64,
    v335: i8,
    v336: i128,
    v337: u64,
    v338: i64,
    v339: i64,
    v34: i64,
    v340: i64,
    v341: i64,
    v342: i64,
    v345: u64,
    v346: f64,
    v347: i64,
    v348: u64,
    v349: i64,
    v35: i8,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: u64,
    v355: u64,
    v356: i64,
    v357: i32,
    v358: i8,
    v359: i64,
    v36: i64,
    v360: i64,
    v361: f64,
    v362: u64,
    v363: i64,
    v364: i64,
    v365: i64,
    v366: i64,
    v367: i64,
    v368: i64,
    v369: i64,
    v37: i64,
    v370: u64,
    v371: u64,
    v372: i64,
    v373: i32,
    v374: i8,
    v375: i64,
    v376: i64,
    v377: i64,
    v378: i64,
    v379: i64,
    v38: i64,
    v380: f64,
    v381: i64,
    v382: i64,
    v383: i64,
    v384: i64,
    v385: u64,
    v386: u64,
    v387: i64,
    v388: i32,
    v389: i8,
    v39: i64,
    v390: i64,
    v391: f64,
    v392: u64,
    v393: u64,
    v394: i64,
    v395: i64,
    v396: u64,
    v397: u64,
    v398: u64,
    v399: i64,
    v40: i64,
    v400: i32,
    v401: i8,
    v402: i64,
    v403: i64,
    v404: u64,
    v405: i64,
    v406: i64,
    v407: i64,
    v408: i64,
    v409: i64,
    v41: u64,
    v410: i64,
    v411: u64,
    v412: u64,
    v413: i64,
    v414: i32,
    v415: i8,
    v416: i64,
    v417: u64,
    v418: f64,
    v419: i64,
    v42: u64,
    v420: i64,
    v421: i64,
    v422: i64,
    v423: i64,
    v424: i64,
    v425: u64,
    v426: u64,
    v427: i64,
    v428: i32,
    v429: i8,
    v43: i64,
    v430: i64,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: u64,
    v437: i64,
    v438: u64,
    v439: i64,
    v44: i32,
    v440: i64,
    v441: u64,
    v442: u64,
    v443: u64,
    v444: i64,
    v445: i32,
    v446: i8,
    v447: i64,
    v448: u64,
    v449: i64,
    v45: i8,
    v450: u64,
    v451: u64,
    v452: i64,
    v453: i64,
    v454: i64,
    v455: u64,
    v456: u64,
    v457: u64,
    v458: i64,
    v459: i32,
    v46: i64,
    v460: i8,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: u64,
    v469: u64,
    v47: i64,
    v470: i64,
    v471: i32,
    v472: i8,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v478: u64,
    v479: u64,
    v48: i64,
    v480: i64,
    v481: u64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: u64,
    v486: f64,
    v487: u64,
    v488: i64,
    v489: i64,
    v49: u64,
    v490: i64,
    v491: u64,
    v492: i64,
    v493: u64,
    v494: u64,
    v495: i64,
    v496: i32,
    v497: i8,
    v498: i64,
    v499: i64,
    v5: u32,
    v500: u64,
    v501: u64,
    v502: i64,
    v503: i64,
    v504: u64,
    v505: i64,
    v506: u64,
    v507: u64,
    v508: u64,
    v509: u64,
    v51: u64,
    v511: u64,
    v512: i64,
    v513: u64,
    v514: i64,
    v515: i64,
    v516: i64,
    v517: i64,
    v518: i64,
    v519: i64,
    v52: i64,
    v520: i64,
    v521: i64,
    v522: i64,
    v523: i64,
    v524: i64,
    v525: i64,
    v526: i64,
    v527: i64,
    v528: i64,
    v529: i64,
    v53: i64,
    v530: i64,
    v531: i64,
    v532: i64,
    v533: i64,
    v534: i64,
    v535: i64,
    v536: i64,
    v537: i64,
    v538: i64,
    v539: u64,
    v54: i128,
    v540: u64,
    v541: i128,
    v542: i128,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i128,
    v547: i64,
    v548: i64,
    v549: u64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v556: i8,
    v557: i64,
    v558: i64,
    v559: u64,
    v56: i64,
    v560: f64,
    v561: f64,
    v562: f64,
    v563: f64,
    v564: f64,
    v565: f64,
    v566: f64,
    v567: f64,
    v568: f64,
    v569: f64,
    v57: f64,
    v570: i64,
    v571: u64,
    v572: i64,
    v573: i8,
    v574: u64,
    v575: f64,
    v576: f64,
    v577: f64,
    v578: f64,
    v579: f64,
    v58: i64,
    v580: f64,
    v581: i64,
    v582: i64,
    v583: i64,
    v585: f64,
    v586: u64,
    v587: f64,
    v588: f64,
    v589: f64,
    v59: i64,
    v590: i64,
    v591: u64,
    v592: u64,
    v594: i128,
    v595: i128,
    v597: u64,
    v598: i64,
    v599: i128,
    v6: u64,
    v60: i64,
    v601: i32,
    v602: u64,
    v603: u64,
    v604: u64,
    v605: u16,
    v608: i64,
    v609: i128,
    v61: i64,
    v610: i128,
    v611: i128,
    v612: i128,
    v613: f64,
    v614: i64,
    v615: i128,
    v616: i128,
    v617: i128,
    v618: i64,
    v619: i64,
    v62: u64,
    v620: i64,
    v621: u64,
    v622: i64,
    v623: u64,
    v624: i64,
    v625: i64,
    v626: u64,
    v627: i64,
    v628: u64,
    v629: i64,
    v63: u64,
    v630: i64,
    v631: i64,
    v632: f32,
    v633: i64,
    v634: u64,
    v635: f32,
    v636: f32,
    v637: f32,
    v638: f32,
    v639: f32,
    v64: i64,
    v640: f32,
    v641: f32,
    v642: f32,
    v643: i64,
    v644: u64,
    v645: u64,
    v646: i64,
    v647: i64,
    v648: u64,
    v649: u64,
    v65: i32,
    v650: i128,
    v651: u64,
    v652: f64,
    v653: f64,
    v654: i128,
    v655: i128,
    v656: u64,
    v657: f64,
    v658: i128,
    v659: i128,
    v66: i8,
    v660: f64,
    v661: f64,
    v662: u64,
    v663: i64,
    v664: i128,
    v665: i128,
    v666: i128,
    v667: i64,
    v668: i64,
    v669: i64,
    v67: bool,
    v670: i64,
    v672: i128,
    v673: i64,
    v674: i8,
    v675: i64,
    v676: i64,
    v677: i64,
    v678: i64,
    v679: i64,
    v68: i64,
    v680: u64,
    v681: u64,
    v682: i64,
    v683: i32,
    v684: i8,
    v685: i64,
    v686: i64,
    v687: f64,
    v688: i64,
    v689: i64,
    v69: f64,
    v690: i64,
    v691: i64,
    v692: u64,
    v693: i64,
    v694: i64,
    v695: i64,
    v696: i64,
    v697: i64,
    v698: i64,
    v699: i64,
    v7: i64,
    v70: f64,
    v700: i64,
    v701: u64,
    v702: u64,
    v703: i64,
    v704: i32,
    v705: i8,
    v706: i64,
    v707: i64,
    v708: f64,
    v709: f64,
    v71: i64,
    v710: i64,
    v711: i64,
    v712: i64,
    v713: i64,
    v714: u64,
    v715: u64,
    v716: i64,
    v717: i32,
    v718: i8,
    v719: i64,
    v72: i64,
    v720: i64,
    v721: f64,
    v722: i64,
    v723: i64,
    v724: i64,
    v725: i64,
    v726: i64,
    v727: f64,
    v728: i64,
    v729: u64,
    v73: u64,
    v730: u64,
    v731: i64,
    v732: i32,
    v733: i8,
    v734: i64,
    v735: i64,
    v736: i64,
    v737: i64,
    v738: i64,
    v739: f64,
    v74: i64,
    v740: i64,
    v741: u64,
    v742: u64,
    v743: i64,
    v744: i32,
    v745: i8,
    v746: i64,
    v747: i64,
    v748: i64,
    v749: i64,
    v75: i64,
    v750: i64,
    v751: i64,
    v752: i64,
    v753: i64,
    v754: u64,
    v755: u64,
    v756: i64,
    v757: i32,
    v758: i8,
    v759: i64,
    v76: i64,
    v760: i64,
    v761: i64,
    v762: i128,
    v763: i64,
    v764: i64,
    v765: u64,
    v766: u64,
    v767: u64,
    v768: u64,
    v769: i64,
    v77: i64,
    v770: f64,
    v771: i128,
    v772: i128,
    v773: i128,
    v774: i128,
    v775: i64,
    v776: i64,
    v777: i64,
    v778: i64,
    v779: u64,
    v78: i64,
    v780: i64,
    v781: i64,
    v782: u64,
    v783: u64,
    v784: i64,
    v785: i64,
    v786: i64,
    v787: i64,
    v788: u64,
    v789: i64,
    v79: i64,
    v790: i128,
    v791: f64,
    v792: i64,
    v793: i64,
    v794: i64,
    v795: i64,
    v796: i64,
    v797: i128,
    v798: i128,
    v799: i64,
    v80: i64,
    v800: i64,
    v801: i128,
    v802: i64,
    v803: i64,
    v804: i64,
    v805: i64,
    v806: i64,
    v807: i64,
    v808: i64,
    v809: i128,
    v81: u64,
    v810: i64,
    v811: f64,
    v812: f64,
    v813: i64,
    v814: i64,
    v815: i64,
    v816: i128,
    v817: i64,
    v818: i64,
    v819: i128,
    v82: u64,
    v820: i128,
    v821: i128,
    v822: i128,
    v823: i128,
    v824: i64,
    v825: i128,
    v826: i128,
    v827: i128,
    v828: i64,
    v829: i128,
    v83: i64,
    v830: i64,
    v831: i128,
    v832: i128,
    v833: i128,
    v834: i128,
    v835: i64,
    v836: i128,
    v837: i128,
    v838: i128,
    v839: i64,
    v84: i32,
    v840: i128,
    v841: i128,
    v842: i128,
    v843: i128,
    v844: i128,
    v845: i128,
    v846: i128,
    v847: i64,
    v848: i128,
    v849: i128,
    v85: i8,
    v850: f64,
    v851: i128,
    v852: f64,
    v853: i128,
    v854: i64,
    v855: u64,
    v856: i64,
    v857: i64,
    v858: i64,
    v859: i64,
    v86: i64,
    v860: i64,
    v861: u64,
    v862: i64,
    v863: u64,
    v864: i64,
    v865: i64,
    v866: i64,
    v867: i64,
    v868: i64,
    v869: u64,
    v87: i64,
    v870: i64,
    v871: i64,
    v872: i64,
    v873: i64,
    v874: i128,
    v875: u64,
    v876: i64,
    v877: i64,
    v878: i128,
    v879: i128,
    v88: i64,
    v880: i128,
    v881: u64,
    v882: i64,
    v883: i64,
    v884: i128,
    v885: i128,
    v886: i128,
    v887: i128,
    v888: i64,
    v889: i64,
    v89: i64,
    v890: i128,
    v891: i128,
    v892: i128,
    v893: i128,
    v894: i64,
    v895: i64,
    v896: i128,
    v897: i128,
    v898: i128,
    v899: i128,
    v9: u64,
    v90: i64,
    v900: i64,
    v901: i64,
    v902: i128,
    v903: i128,
    v904: i128,
    v905: i128,
    v906: i64,
    v907: i64,
    v908: i128,
    v909: i128,
    v91: i64,
    v910: i128,
    v911: i128,
    v913: u64,
    v915: i64,
    v916: i128,
    v917: i64,
    v918: i64,
    v92: i64,
    v920: u128,
    v921: u128,
    v922: i64,
    v923: u128,
    v924: i64,
    v925: f64,
    v927: f64,
    v928: i64,
    v929: u64,
    v93: u64,
    v930: u64,
    v931: i128,
    v932: f64,
    v933: f64,
    v935: u64,
    v936: i128,
    v937: i8,
    v938: i128,
    v939: i128,
    v94: u64,
    v940: u64,
    v941: u64,
    v942: i64,
    v943: f64,
    v944: i8,
    v945: i64,
    v946: i64,
    v947: u64,
    v948: i128,
    v949: i64,
    v95: i64,
    v950: i128,
    v952: i128,
    v953: i64,
    v954: i64,
    v955: u64,
    v956: i64,
    v957: i64,
    v958: u64,
    v959: i64,
    v96: i32,
    v960: f64,
    v961: f64,
    v962: u64,
    v963: i128,
    v965: i128,
    v966: i64,
    v967: i64,
    v968: i64,
    v969: u64,
    v97: i8,
    v970: i128,
    v971: i128,
    v972: u64,
    v973: u64,
    v974: i64,
    v975: f64,
    v976: i64,
    v977: u64,
    v978: i128,
    v979: u64,
    v98: i64,
    v980: i64,
    v981: i64,
    v982: i128,
    v983: i128,
    v984: i64,
    v985: u64,
    v986: f64,
    v987: i64,
    v988: i64,
    v989: u64,
    v99: i64,
    v990: i128,
    v991: i128,
    v992: i128,
    v993: i64,
    v994: f64,
}

// split-helper 1/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part0(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v934;
            // __m256i v951;
            // __m256i v964;
            l.v7 = l.a1;
            return Some(if (((l.a3 as i64) < 4_i64) || (l.a2 != 1179937895_i64)) { 1 } else { 7 });
        }
        1 => {
            l.v10 = 9_i64;
            l.v14 = malloc(&[9_i64]);
            return Some(if (l.v14 == 0_i64) { 2 } else { 5 });
        }
        2 => {
            l.v651 = (({ let _ = 1_i64; 9_i64 }) as u64);
            return Some(3);
        }
        3 => {
            l.v656 = ((l.v651 as i64) as u64);
            return Some(1863);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v12 = l.v14;
            let _ = (l.v14, 5496397471757397870_i64);
            let _ = ((l.v14.wrapping_add(8_i64)), 66_i64);
            return Some(14);
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v9 = ((l.a3 as i64) as u64);
            l.v945 = (((((l.v945 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64)));
            return Some(if ((l.a3 as i64) < 20_i64) { 8 } else { 21 });
        }
        8 => {
            l.v924 = -1_i64;
            return Some(9);
        }
        9 => {
            l.v10 = 21_i64;
            l.v11 = malloc(&[21_i64]);
            return Some(if (l.v11 != 0_i64) { 10 } else { 16 });
        }
        10 => {
            l.v12 = l.v11;
            let _ = qmemcpy(&[l.v11, ("GLB has no JSON chunk".as_ptr() as i64), 21_i64]);
            return Some(if ((l.v924.wrapping_sub(1_i64)) <= -3_i64) { 11 } else { 13 });
        }
        11 => {
            let _ = free(&[(l.v6 as i64)]);
            l.v10 = 21_i64;
            l.v13 = 21_i64;
            return Some(113);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v13 = l.v10;
            return Some(113);
        }
        15 => {
            return Some(16);
        }
        16 => {
            let _ = sub_16c973(&[1_i64, 21_i64]);
            return Some(17);
        }
        17 => {
            let _ = sub_16c973(&[1_i64, (l.v9 as i64)]);
            return Some(18);
        }
        18 => {
            let _ = sub_16c973(&[1_i64, 13_i64]);
            return Some(19);
        }
        19 => {
            l.v633 = l.v631;
            return Some(20);
        }
        20 => {
            let _ = sub_172658(&[l.v633, (l.v626 as i64), 0_i64]);
            return Some(21);
        }
        21 => {
            let _ = (((((l.v978 as i64).wrapping_add(0_i64)) as u32) as i64), (l.a5 as i64));
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), l.a4);
            l.v922 = l.a1;
            l.v924 = -1_i64;
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u32);
            l.v15 = (12_i64 as u64);
            l.v16 = (20_i64 as u64);
            return Some(22);
        }
        22 => {
            return Some(if (((l.v15 as i64) > -5_i64) || (((l.v15 as i64).wrapping_add(4_i64)) > (l.v9 as i64))) { 23 } else { 24 });
        }
        23 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(24);
        }
        24 => {
            l.v17 = (((l.v15 as i64).wrapping_add(8_i64)) as u64);
            return Some(if (((l.v15 as i64).wrapping_add(8_i64)) > (l.v9 as i64)) { 25 } else { 26 });
        }
        25 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(26);
        }
        26 => {
            l.v18 = ((l.a2.wrapping_add((l.v15 as i64))) as u64);
            return Some(if (((l.v16 as i64).wrapping_add((l.v18 as i64))) > (l.v9 as i64)) { 27 } else { 32 });
        }
        27 => {
            l.v10 = 13_i64;
            l.v32 = malloc(&[13_i64]);
            return Some(if (l.v32 != 0_i64) { 28 } else { 30 });
        }
        28 => {
            l.v12 = l.v32;
            let _ = qmemcpy(&[l.v32, ("truncated GLB".as_ptr() as i64), 13_i64]);
            l.v13 = 13_i64;
            return Some(110);
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(18);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v19 = ((l.a2.wrapping_add(((l.v15 as i64).wrapping_add(4_i64)))) as i32);
            l.v20 = (l.a2.wrapping_add((l.v16 as i64)));
            return Some(if ((l.v19 as i64) == 5130562_i64) { 33 } else { 50 });
        }
        33 => {
            let _ = ((((l.v917.wrapping_add(0_i64)) as u32) as i64), (l.v5 as i64));
            return Some(if ((l.v18 as i64) == ((0.0_f64).to_bits() as i64)) { 34 } else { 38 });
        }
        34 => {
            l.v27 = (0_i64.wrapping_add(1_i64));
            return Some(if ((l.v924.wrapping_sub(1_i64)) > -3_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(48);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(47);
        }
        38 => {
            l.v26 = malloc(&[(l.v18 as i64)]);
            return Some(if (l.v26 == 0_i64) { 39 } else { 43 });
        }
        39 => {
            l.v779 = (({ let _ = 1_i64; (l.v18 as i64) }) as u64);
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part1(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _bittest64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1776aa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21cac0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585ed0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = (l.v778, (l.v779 as i64));
            return Some(41);
        }
        41 => {
            l.v780 = (l.v778.wrapping_add(2_i64));
            return Some(709);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v27 = l.v26;
            let _ = memcpy(&[l.v26, l.v20, (l.v18 as i64)]);
            return Some(if ((l.v924.wrapping_sub(1_i64)) > -3_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(48);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(47);
        }
        47 => {
            let _ = free(&[l.ptr]);
            return Some(48);
        }
        48 => {
            l.v928 = (l.v18 as i64);
            l.ptr = l.v27;
            l.v924 = (l.v18 as i64);
            l.v5 = ((l.v917.wrapping_add(0_i64)) as u32);
            return Some(116);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(if ((l.v19 as i64) != 1313821514_i64) { 51 } else { 53 });
        }
        51 => {
            return Some(116);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = ((0_i64.wrapping_add(3_i64)), l.v20);
            l.v935 = ((l.v18 as i64) as u64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            l.v936 = (0_i64 as i128);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            l.v937 = (128_i64 as i8);
            let _ = sub_585ed0(&[0_i64, 0_i64]);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 255_i64) { 54 } else { 89 });
        }
        54 => {
            l.v5 = ((0_i64.wrapping_add(0_i64)) as u32);
            l.v21 = 4294977024_i64;
            return Some(if ((l.v936 as i64) >= (l.v935 as i64)) { 55 } else { 61 });
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(95);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(94);
        }
        60 => {
            return Some(61);
        }
        61 => {
            l.v22 = (0_i64.wrapping_add(1_i64));
            l.v23 = ((l.v936 as i64).wrapping_add(1_i64));
            return Some(62);
        }
        62 => {
            return Some(if true { 63 } else { 70 });
        }
        63 => {
            l.v24 = (((0_i64.wrapping_add(3_i64)).wrapping_add((l.v23.wrapping_sub(1_i64)))) as u64);
            return Some(if (((l.v24 as i64) > 32_i64) || (!(_bittest64(&[l.v21, (l.v24 as i64)]) != 0_i64))) { 64 } else { 66 });
        }
        64 => {
            return Some(70);
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = ((l.v936 as i64), l.v23);
            l.v25 = ((l.v23.wrapping_sub((l.v935 as i64))).wrapping_add(1_i64));
            l.v23 = (l.v23 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v25 == 1_i64) { 67 } else { 69 });
        }
        67 => {
            return Some(56);
        }
        68 => {
            return Some(69);
        }
        69 => {
            return Some(62);
        }
        70 => {
            l.v913 = ((0_i64.wrapping_add(3_i64)) as u64);
            let _ = ((l.v917.wrapping_add(0_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v959.wrapping_add(0_i64)), 22_i64);
            l.v28 = sub_1776aa0(&[(0_i64.wrapping_add(3_i64)), (l.v24 as i64), (0_i64.wrapping_add(3_i64))]);
            let _ = ((0_i64.wrapping_add(1_i64)), sub_21cac0(&[l.v959, l.v28]));
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(if ((l.v5 as i64) >= 3_i64) { 71 } else { 88 });
        }
        71 => {
            l.v29 = ((l.v913 as i64) as u64);
            return Some(if ((l.v5 as i64) != 3_i64) { 72 } else { 85 });
        }
        72 => {
            return Some(if ((l.v5 as i64) != 4_i64) { 73 } else { 84 });
        }
        73 => {
            return Some(if (l.v22 != 0_i64) { 74 } else { 75 });
        }
        74 => {
            let _ = ((l.v959.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(2_i64)), l.v22);
            let _ = ((l.v959.wrapping_add(3_i64)), (l.v917.wrapping_add(0_i64)));
            let _ = ((l.v959.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(6_i64)), l.v22);
            let _ = ((l.v959.wrapping_add(7_i64)), (l.v917.wrapping_add(0_i64)));
            l.v31 = 1_i64;
            return Some(76);
        }
        75 => {
            l.v31 = 0_i64;
            l.v29 = (0_i64 as u64);
            return Some(76);
        }
        76 => {
            let _ = ((l.v959.wrapping_add(0_i64)), l.v31);
            let _ = ((l.v959.wrapping_add(4_i64)), l.v31);
            let _ = ((l.v959.wrapping_add(8_i64)), (l.v29 as i64));
            return Some(77);
        }
        77 => {
            return Some(if true { 78 } else { 82 });
        }
        78 => {
            let _ = sub_17772f0(&[0_i64, l.v959]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 79 } else { 81 });
        }
        79 => {
            return Some(82);
        }
        _ => None,
    }
}

// split-helper 3/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part2(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57dda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_587090 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = sub_57dda0(&[0_i64]);
            return Some(77);
        }
        82 => {
            return Some(90);
        }
        83 => {
            return Some(84);
        }
        84 => {
            let _ = sub_57d8a0(&[(l.v917.wrapping_add(0_i64)), (l.v913 as i64)]);
            return Some(85);
        }
        85 => {
            return Some(if (l.v22 != 0_i64) { 86 } else { 87 });
        }
        86 => {
            let _ = free(&[(l.v917.wrapping_add(0_i64))]);
            return Some(87);
        }
        87 => {
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v5 = ((((((l.v5 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64))) as u32);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(97);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(95);
        }
        95 => {
            return Some(if ((l.v5 as i64) == 255_i64) { 96 } else { 115 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v34 = (0_i64.wrapping_add(1_i64));
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 0_i64);
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add(24_i64)) != 0_i64) { 98 } else { 99 });
        }
        98 => {
            let _ = ((l.v959.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v959.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(2_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(24_i64)));
            let _ = ((l.v959.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(4_i64)), ((0_i64.wrapping_add(1_i64)).wrapping_add(32_i64)));
            let _ = ((l.v959.wrapping_add(5_i64)), 0_i64);
            l.v35 = (sub_34ccb0(&[0_i64, 0_i64, 0_i64, l.v959]) as i8);
            return Some(100);
        }
        99 => {
            l.v35 = (sub_1774c90(&[(0_i64.wrapping_add(1_i64)), 0_i64]) as i8);
            return Some(100);
        }
        100 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 101 } else { 102 });
        }
        101 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v944 as i64), 0_i64, 0_i64]);
            return Some(102);
        }
        102 => {
            l.v12 = (0_i64.wrapping_add(1_i64));
            l.v13 = (0_i64.wrapping_add(0_i64));
            l.v10 = (0_i64.wrapping_add(2_i64));
            return Some(if (l.v34 == 1_i64) { 103 } else { 106 });
        }
        103 => {
            l.v46 = ((l.v34.wrapping_add(8_i64)) & 3_i64);
            return Some(if (((l.v46.wrapping_sub(2_i64)) >= 2_i64) && (l.v46 != 0_i64)) { 104 } else { 105 });
        }
        104 => {
            let _ = ((l.v34.wrapping_add(8_i64)).wrapping_sub(1_i64));
            return Some(105);
        }
        105 => {
            return Some(109);
        }
        106 => {
            return Some(if ((l.v34 == 0_i64) && ((l.v34.wrapping_add(16_i64)) != 0_i64)) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[(l.v34.wrapping_add(8_i64))]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            let _ = free(&[l.v34]);
            return Some(110);
        }
        110 => {
            l.v7 = l.v922;
            return Some(if ((l.v924.wrapping_sub(1_i64)) <= -3_i64) { 111 } else { 112 });
        }
        111 => {
            let _ = free(&[l.ptr]);
            return Some(112);
        }
        112 => {
            let _ = sub_587090(&[l.v945]);
            return Some(113);
        }
        113 => {
            let _ = ((l.v7.wrapping_add(1_i64)), l.v13);
            let _ = ((l.v7.wrapping_add(2_i64)), l.v12);
            let _ = ((l.v7.wrapping_add(3_i64)), l.v10);
            let _ = (l.v7, -1_i64);
            return None;
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = (((l.v990 as i64).wrapping_add(3_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = (((l.v990 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            l.v30 = (0_i64.wrapping_add(3_i64));
            l.v913 = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = (l.v917, (0_i64.wrapping_add(1_i64)));
            let _ = sub_587090(&[l.v945]);
            l.v945 = (((((l.v945 as i64) >> 8) << 8) | (((l.v5 as i64) as u8) as i64)));
            l.v945 = (((l.v945 as u32) as i64) | (((l.v990 as i64).wrapping_add(3_i64)).wrapping_shl(32)));
            let _ = ((l.v945.wrapping_add(1_i64)), ((l.v990 as i64).wrapping_add(0_i64)));
            let _ = (l.v946, l.v917);
            l.v966 = l.v30;
            l.v947 = (l.v30 as u64);
            return Some(116);
        }
        116 => {
            l.v15 = (((l.v17 as i64).wrapping_add((l.v18 as i64))) as u64);
            l.v16 = (((l.v17 as i64).wrapping_add(((l.v18 as i64).wrapping_add(8_i64)))) as u64);
            return Some(if ((l.v16 as i64) <= (l.v9 as i64)) { 22 } else { 117 });
        }
        117 => {
            return Some(if ((l.v5 as i64) == 255_i64) { 118 } else { 120 });
        }
        118 => {
            l.v7 = l.v922;
            l.v6 = (l.ptr as u64);
            return Some(9);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part3(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v33 = (((((((((l.v945 as u64) >> 8) as u8) as i64).wrapping_shl((16_i64 as u32))) | (l.v945.wrapping_add(5_i64))).wrapping_shl((40_i64 as u32))) | (((l.v945.wrapping_add(1_i64)).wrapping_shl((8_i64 as u32))) | (l.v5 as i64))) as u64);
            let _ = ((l.v948 as i64), (l.v946.wrapping_add(0_i64)));
            let _ = (((l.v948 as i64).wrapping_add(1_i64)), (l.v913 as i64));
            l.v949 = l.v966;
            let _ = ((l.v946.wrapping_add(0_i64)), l.ptr);
            let _ = ((l.v946.wrapping_add(1_i64)), l.v928);
            l.v947 = ((l.v33 as i64) as u64);
            l.v945 = l.v924;
            l.v915 = (l.v33 as i64);
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v948 as i64));
            return Some(if (((l.v33 as i64) != 5_i64) || ((l.v948 as i64) == 0_i64)) { 121 } else { 123 });
        }
        121 => {
            return Some(142);
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v913 as i64));
            l.v36 = (l.v917.wrapping_add(0_i64));
            return Some(124);
        }
        124 => {
            l.v37 = (l.v36.wrapping_add(180_i64));
            l.ptr = l.v36;
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), (l.v36.wrapping_add(313_i64)));
            l.v38 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v916 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v39 = -1_i64;
            return Some(125);
        }
        125 => {
            return Some(if (l.v38 == 0_i64) { 126 } else { 132 });
        }
        126 => {
            l.v39 = ((l.v916 as i64).wrapping_add(0_i64));
            return Some(127);
        }
        127 => {
            return Some(if ((l.v918.wrapping_add(0_i64)) == 0_i64) { 128 } else { 130 });
        }
        128 => {
            return Some(142);
        }
        129 => {
            return Some(130);
        }
        130 => {
            let _ = (((l.v918.wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v36 = (l.ptr.wrapping_add((l.v39.wrapping_add(79_i64))));
            return Some(124);
        }
        131 => {
            return Some(132);
        }
        132 => {
            l.v40 = (l.v37.wrapping_add(12_i64));
            l.v41 = ((l.v37.wrapping_add(2_i64)) as u64);
            l.v42 = (((l.v41 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v41 as i64) >= 5_i64) { 133 } else { 134 });
        }
        133 => {
            l.v41 = (5_i64 as u64);
            return Some(134);
        }
        134 => {
            l.v43 = ((l.v42 as i64).wrapping_neg());
            l.v44 = (memcmp(&[0_i64, (l.v37.wrapping_add(1_i64)), (l.v41 as i64)]) as i32);
            return Some(if ((l.v44 as i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            l.v43 = (l.v44 as i64);
            return Some(136);
        }
        136 => {
            l.v45 = (((if (l.v43 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v43 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v39 = (l.v39 as i64).wrapping_add(1_i64) as i64;
            l.v38 = (l.v38 as i64).wrapping_sub(24_i64);
            l.v37 = l.v40;
            return Some(if ((l.v45 as i64) == 1_i64) { 125 } else { 137 });
        }
        137 => {
            return Some(if ((l.v45 as i64) != 0_i64) { 138 } else { 140 });
        }
        138 => {
            return Some(127);
        }
        139 => {
            return Some(140);
        }
        140 => {
            l.v47 = (32_i64.wrapping_mul(l.v39));
            return Some(if ((l.ptr.wrapping_add(l.v47)) != 4_i64) { 141 } else { 143 });
        }
        141 => {
            return Some(142);
        }
        142 => {
            l.v956 = 0_i64;
            l.v957 = 0_i64;
            l.v958 = (0_i64 as u64);
            l.v930 = (8_i64 as u64);
            l.v51 = (0_i64 as u64);
            l.v973 = (0_i64 as u64);
            return Some(506);
        }
        143 => {
            let _ = sub_57c430(&[l.v956, (l.ptr.wrapping_add((l.v47.wrapping_add(8_i64))))]);
            return Some(if ((l.v958 as i64) >= 54901024028897476_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(1714);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.ptr = l.v957;
            l.v51 = ((l.v958 as i64) as u64);
            l.v52 = (168_i64.wrapping_mul((l.v958 as i64)));
            return Some(if ((168_i64.wrapping_mul((l.v958 as i64))) != 0_i64) { 147 } else { 151 });
        }
        147 => {
            l.v53 = sub_308640(&[(168_i64.wrapping_mul((l.v958 as i64))), 8_i64]);
            l.v973 = ((l.v51 as i64) as u64);
            l.v930 = (l.v53 as u64);
            return Some(if (l.v53 == 0_i64) { 148 } else { 150 });
        }
        148 => {
            let _ = sub_16c973(&[8_i64, l.v52]);
            return Some(142);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(152);
        }
        151 => {
            l.v930 = (8_i64 as u64);
            l.v973 = (0_i64 as u64);
            return Some(152);
        }
        152 => {
            return Some(if ((l.v51 as i64) != 0_i64) { 153 } else { 505 });
        }
        153 => {
            l.v787 = l.ptr;
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), (l.ptr.wrapping_add((32_i64.wrapping_mul((l.v51 as i64))))));
            l.v788 = (((l.v930 as i64).wrapping_add(144_i64)) as u64);
            l.v789 = 0_i64;
            return Some(154);
        }
        154 => {
            return Some(if (2_i64 != 0_i64) { 155 } else { 503 });
        }
        155 => {
            l.v792 = sub_177ccd0(&[0_i64, 6_i64]);
            return Some(if ((l.v792 != 0_i64) && ({ let _ = ({ l.v793 = l.v792; (l.v793 as i64) }); (l.v792 == 4_i64) })) { 156 } else { 497 });
        }
        156 => {
            l.v794 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if (l.v794 == 0_i64) { 157 } else { 447 });
        }
        157 => {
            let _ = (l.v918, 0_i64);
            l.v916 = (0_i64 as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v793.wrapping_add(3_i64)) < 15_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(192);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part4(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v795 = (l.v793.wrapping_add(2_i64));
            l.v916 = (0_i64 as i128);
            let _ = (l.v918, 0_i64);
            return Some(if ((l.v795.wrapping_add(384_i64)) == 2_i64) { 161 } else { 438 });
        }
        161 => {
            l.v796 = (l.v795.wrapping_add(392_i64));
            return Some(if (l.v796 == 2_i64) { 162 } else { 167 });
        }
        162 => {
            l.v797 = ((l.v795.wrapping_add(400_i64)) as i128);
            return Some(163);
        }
        163 => {
            let _ = (l.v918, (l.v797 as i64));
            return Some(if ((l.v795.wrapping_add(416_i64)) == 2_i64) { 164 } else { 166 });
        }
        164 => {
            return Some(172);
        }
        165 => {
            return Some(166);
        }
        166 => {
            return Some(437);
        }
        167 => {
            return Some(if (l.v796 == 1_i64) { 168 } else { 170 });
        }
        168 => {
            l.v797 = (0_i64 as i128);
            let _ = ((l.v797 as i64), (l.v795.wrapping_add(400_i64)));
            return Some(163);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v843 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v795.wrapping_add(400_i64)), 0_i64]), 0_i64]) as i128);
            l.v844 = (_mm_unpackhi_pd(&[(l.v843 as i64), (l.v843 as i64)]) as i128);
            let _ = (((l.v844 as i64).wrapping_add(0_i64)), (((l.v844 as i64).wrapping_add(0_i64)).wrapping_add(((l.v843 as i64).wrapping_add(0_i64)))));
            let _ = (l.v918, (l.v844 as i64));
            return Some(if ((l.v795.wrapping_add(416_i64)) == 2_i64) { 171 } else { 436 });
        }
        171 => {
            return Some(172);
        }
        172 => {
            l.v818 = (l.v795.wrapping_add(424_i64));
            return Some(if (l.v818 == 2_i64) { 173 } else { 179 });
        }
        173 => {
            l.v819 = ((l.v795.wrapping_add(432_i64)) as i128);
            return Some(174);
        }
        174 => {
            l.v916 = ((l.v819 as i64) as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v795.wrapping_add(448_i64)) == 2_i64) { 175 } else { 177 });
        }
        175 => {
            return Some(186);
        }
        176 => {
            return Some(177);
        }
        177 => {
            return Some(192);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(if (l.v818 == 1_i64) { 180 } else { 182 });
        }
        180 => {
            l.v819 = (0_i64 as i128);
            let _ = (((l.v819 as i64).wrapping_add(0_i64)), (l.v795.wrapping_add(432_i64)));
            return Some(174);
        }
        181 => {
            return Some(182);
        }
        182 => {
            l.v845 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v795.wrapping_add(432_i64)), 0_i64]), 0_i64]) as i128);
            l.v846 = (_mm_unpackhi_pd(&[(l.v845 as i64), (l.v845 as i64)]) as i128);
            let _ = (((l.v846 as i64).wrapping_add(0_i64)), (((l.v846 as i64).wrapping_add(0_i64)).wrapping_add(((l.v845 as i64).wrapping_add(0_i64)))));
            l.v916 = ((l.v846 as i64) as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v795.wrapping_add(448_i64)) != 2_i64) { 183 } else { 185 });
        }
        183 => {
            return Some(192);
        }
        184 => {
            return Some(185);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v847 = (l.v795.wrapping_add(456_i64));
            return Some(if (l.v847 != 2_i64) { 187 } else { 433 });
        }
        187 => {
            return Some(if (l.v847 == 1_i64) { 188 } else { 190 });
        }
        188 => {
            l.v798 = (0_i64 as i128);
            let _ = (((l.v798 as i64).wrapping_add(0_i64)), (l.v795.wrapping_add(464_i64)));
            return Some(434);
        }
        189 => {
            return Some(190);
        }
        190 => {
            l.v825 = ((l.v795.wrapping_add(464_i64)) as i128);
            return Some(191);
        }
        191 => {
            l.v848 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v825 as i64), 0_i64]), 0_i64]) as i128);
            l.v849 = (_mm_unpackhi_pd(&[(l.v848 as i64), (l.v848 as i64)]) as i128);
            let _ = (((l.v849 as i64).wrapping_add(0_i64)), (((l.v849 as i64).wrapping_add(0_i64)).wrapping_add(((l.v848 as i64).wrapping_add(0_i64)))));
            l.n = ((l.v849 as i64) as u128);
            return Some(192);
        }
        192 => {
            l.v802 = sub_177ccd0(&[0_i64, 4_i64]);
            l.v803 = 1_i64;
            return Some(if ((l.v802 == 0_i64) || (l.v802 != 3_i64)) { 193 } else { 195 });
        }
        193 => {
            return Some(204);
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v804 = (l.v802.wrapping_add(24_i64));
            return Some(if (l.v804 < 0_i64) { 196 } else { 198 });
        }
        196 => {
            return Some(1714);
        }
        197 => {
            return Some(198);
        }
        198 => {
            return Some(if (l.v804 != 0_i64) { 199 } else { 203 });
        }
        199 => {
            let _ = ((l.src.wrapping_add(0_i64)), (l.v802.wrapping_add(16_i64)));
            l.v805 = sub_308640(&[l.v804, 1_i64]);
            return Some(if (l.v805 == 0_i64) { 200 } else { 202 });
        }
        _ => None,
    }
}

// split-helper 6/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part5(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_16c973(&[1_i64, l.v804]);
            return Some(201);
        }
        201 => {
            let _ = sub_172658(&[(l.v861 as i64), (l.v51 as i64), 0_i64]);
            return Some(202);
        }
        202 => {
            l.v803 = l.v805;
            let _ = memcpy(&[l.v805, (l.src.wrapping_add(0_i64)), l.v804]);
            return Some(205);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v804 = 0_i64;
            return Some(205);
        }
        205 => {
            l.v806 = sub_177ccd0(&[0_i64, 8_i64]);
            let _ = (l.src, 0_i64);
            return Some(if ((l.v806 != 0_i64) && (l.v806 == 4_i64)) { 206 } else { 242 });
        }
        206 => {
            l.v923 = (0_i64 as u128);
            l.v921 = (0_i64 as u128);
            l.v920 = (0_i64 as u128);
            return Some(if ((l.v806.wrapping_add(24_i64)) >= 4_i64) { 207 } else { 241 });
        }
        207 => {
            l.v807 = (l.v806.wrapping_add(16_i64));
            l.v921 = (0_i64 as u128);
            l.v920 = (0_i64 as u128);
            return Some(if (l.v807 == 2_i64) { 208 } else { 216 });
        }
        208 => {
            l.v808 = (l.v807.wrapping_add(8_i64));
            return Some(if (l.v808 == 2_i64) { 209 } else { 211 });
        }
        209 => {
            l.v809 = ((l.v807.wrapping_add(16_i64)) as i128);
            return Some(210);
        }
        210 => {
            l.v920 = ((l.v809 as i64) as u128);
            return Some(215);
        }
        211 => {
            return Some(if (l.v808 == 1_i64) { 212 } else { 214 });
        }
        212 => {
            l.v809 = (0_i64 as i128);
            let _ = (((l.v809 as i64).wrapping_add(0_i64)), (l.v807.wrapping_add(16_i64)));
            return Some(210);
        }
        213 => {
            return Some(214);
        }
        214 => {
            l.v826 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v807.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v827 = (_mm_unpackhi_pd(&[(l.v826 as i64), (l.v826 as i64)]) as i128);
            let _ = (((l.v827 as i64).wrapping_add(0_i64)), (((l.v827 as i64).wrapping_add(0_i64)).wrapping_add(((l.v826 as i64).wrapping_add(0_i64)))));
            l.v920 = ((l.v827 as i64) as u128);
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            return Some(if ((l.v807.wrapping_add(32_i64)) == 2_i64) { 217 } else { 224 });
        }
        217 => {
            l.v828 = (l.v807.wrapping_add(40_i64));
            return Some(if (l.v828 != 0_i64) { 218 } else { 222 });
        }
        218 => {
            return Some(if (l.v828 == 1_i64) { 219 } else { 220 });
        }
        219 => {
            l.v829 = (0_i64 as i128);
            let _ = (((l.v829 as i64).wrapping_add(0_i64)), (l.v807.wrapping_add(48_i64)));
            return Some(221);
        }
        220 => {
            l.v829 = ((l.v807.wrapping_add(48_i64)) as i128);
            return Some(221);
        }
        221 => {
            l.v921 = ((l.v829 as i64) as u128);
            return Some(223);
        }
        222 => {
            l.v833 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v807.wrapping_add(48_i64)), 0_i64]), 0_i64]) as i128);
            l.v834 = (_mm_unpackhi_pd(&[(l.v833 as i64), (l.v833 as i64)]) as i128);
            let _ = (((l.v834 as i64).wrapping_add(0_i64)), (((l.v834 as i64).wrapping_add(0_i64)).wrapping_add(((l.v833 as i64).wrapping_add(0_i64)))));
            l.v921 = ((l.v834 as i64) as u128);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            l.v923 = (0_i64 as u128);
            let _ = (l.src, 0_i64);
            return Some(if ((l.v807.wrapping_add(64_i64)) == 2_i64) { 225 } else { 232 });
        }
        225 => {
            l.v835 = (l.v807.wrapping_add(72_i64));
            return Some(if (l.v835 != 0_i64) { 226 } else { 230 });
        }
        226 => {
            return Some(if (l.v835 == 1_i64) { 227 } else { 228 });
        }
        227 => {
            l.v836 = (0_i64 as i128);
            let _ = ((l.v836 as i64), (l.v807.wrapping_add(80_i64)));
            return Some(229);
        }
        228 => {
            l.v836 = ((l.v807.wrapping_add(80_i64)) as i128);
            return Some(229);
        }
        229 => {
            let _ = (l.src, (l.v836 as i64));
            return Some(231);
        }
        230 => {
            l.v837 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v807.wrapping_add(80_i64)), 0_i64]), 0_i64]) as i128);
            l.v838 = (_mm_unpackhi_pd(&[(l.v837 as i64), (l.v837 as i64)]) as i128);
            let _ = (((l.v838 as i64).wrapping_add(0_i64)), (((l.v838 as i64).wrapping_add(0_i64)).wrapping_add(((l.v837 as i64).wrapping_add(0_i64)))));
            let _ = (l.src, (l.v838 as i64));
            return Some(231);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(if ((l.v807.wrapping_add(96_i64)) == 2_i64) { 233 } else { 240 });
        }
        233 => {
            l.v839 = (l.v807.wrapping_add(104_i64));
            return Some(if (l.v839 != 0_i64) { 234 } else { 238 });
        }
        234 => {
            return Some(if (l.v839 == 1_i64) { 235 } else { 236 });
        }
        235 => {
            l.v840 = (0_i64 as i128);
            let _ = (((l.v840 as i64).wrapping_add(0_i64)), (l.v807.wrapping_add(112_i64)));
            l.v923 = ((l.v840 as i64) as u128);
            return Some(237);
        }
        236 => {
            l.v923 = ((l.v807.wrapping_add(112_i64)) as u128);
            return Some(237);
        }
        237 => {
            return Some(239);
        }
        238 => {
            l.v841 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v807.wrapping_add(112_i64)), 0_i64]), 0_i64]) as i128);
            l.v842 = (_mm_unpackhi_pd(&[(l.v841 as i64), (l.v841 as i64)]) as i128);
            let _ = (((l.v842 as i64).wrapping_add(0_i64)), (((l.v842 as i64).wrapping_add(0_i64)).wrapping_add(((l.v841 as i64).wrapping_add(0_i64)))));
            l.v923 = ((l.v842 as i64) as u128);
            return Some(239);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part6(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(243);
        }
        242 => {
            l.v923 = (0_i64 as u128);
            l.v921 = (0_i64 as u128);
            l.v920 = (0_i64 as u128);
            return Some(243);
        }
        243 => {
            l.v810 = sub_177ccd0(&[0_i64, 5_i64]);
            l.v791 = (((1.0_f64).to_bits() as i64) as f64);
            l.v811 = (((1.0_f64).to_bits() as i64) as f64);
            l.v812 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v810 != 0_i64) { 244 } else { 296 });
        }
        244 => {
            l.v791 = (((1.0_f64).to_bits() as i64) as f64);
            l.v811 = (((1.0_f64).to_bits() as i64) as f64);
            l.v812 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v810 == 4_i64) { 245 } else { 295 });
        }
        245 => {
            l.v791 = (((1.0_f64).to_bits() as i64) as f64);
            l.v811 = (((1.0_f64).to_bits() as i64) as f64);
            l.v812 = (((1.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v810.wrapping_add(24_i64)) >= 3_i64) { 246 } else { 294 });
        }
        246 => {
            l.v813 = (l.v810.wrapping_add(16_i64));
            l.v812 = (((0.0_f64).to_bits() as i64) as f64);
            l.v811 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v813 != 2_i64) { 247 } else { 252 });
        }
        247 => {
            return Some(if ((l.v813.wrapping_add(32_i64)) == 2_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(277);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(263);
        }
        251 => {
            return Some(252);
        }
        252 => {
            l.v814 = (l.v813.wrapping_add(8_i64));
            return Some(if (l.v814 == 2_i64) { 253 } else { 258 });
        }
        253 => {
            l.v811 = ((l.v813.wrapping_add(16_i64)) as f64);
            return Some(if ((l.v813.wrapping_add(32_i64)) == 2_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(277);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(263);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(if (l.v814 == 1_i64) { 259 } else { 273 });
        }
        259 => {
            l.v811 = ((l.v813.wrapping_add(16_i64)) as f64);
            return Some(if ((l.v813.wrapping_add(32_i64)) == 2_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(277);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(263);
        }
        263 => {
            l.v791 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v813.wrapping_add(64_i64)) == 2_i64) { 264 } else { 272 });
        }
        264 => {
            return Some(265);
        }
        265 => {
            l.v830 = (l.v813.wrapping_add(72_i64));
            return Some(if (l.v830 != 0_i64) { 266 } else { 270 });
        }
        266 => {
            return Some(if (l.v830 == 1_i64) { 267 } else { 268 });
        }
        267 => {
            l.v791 = ((l.v813.wrapping_add(80_i64)) as f64);
            return Some(269);
        }
        268 => {
            l.v791 = ((l.v813.wrapping_add(80_i64)) as f64);
            return Some(269);
        }
        269 => {
            return Some(271);
        }
        270 => {
            l.v790 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v813.wrapping_add(80_i64)), 0_i64]), 0_i64]) as i128);
            l.v791 = (((_mm_unpackhi_pd(&[(l.v790 as i64), (l.v790 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v790 as i64).wrapping_add(0_i64)))) as f64);
            return Some(271);
        }
        271 => {
            return Some(272);
        }
        272 => {
            return Some(293);
        }
        273 => {
            l.v831 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v813.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v811 = (((_mm_unpackhi_pd(&[(l.v831 as i64), (l.v831 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v831 as i64).wrapping_add(0_i64)))) as f64);
            return Some(if ((l.v813.wrapping_add(32_i64)) != 2_i64) { 274 } else { 276 });
        }
        274 => {
            return Some(263);
        }
        275 => {
            return Some(276);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v817 = (l.v813.wrapping_add(40_i64));
            return Some(if (l.v817 != 0_i64) { 278 } else { 288 });
        }
        278 => {
            return Some(if (l.v817 == 1_i64) { 279 } else { 283 });
        }
        279 => {
            l.v812 = ((l.v813.wrapping_add(48_i64)) as f64);
            l.v791 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v813.wrapping_add(64_i64)) == 2_i64) { 280 } else { 282 });
        }
        _ => None,
    }
}

// split-helper 8/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part7(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(265);
        }
        281 => {
            return Some(282);
        }
        282 => {
            return Some(287);
        }
        283 => {
            l.v812 = ((l.v813.wrapping_add(48_i64)) as f64);
            l.v791 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v813.wrapping_add(64_i64)) == 2_i64) { 284 } else { 286 });
        }
        284 => {
            return Some(265);
        }
        285 => {
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(292);
        }
        288 => {
            l.v832 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v813.wrapping_add(48_i64)), 0_i64]), 0_i64]) as i128);
            l.v812 = (((_mm_unpackhi_pd(&[(l.v832 as i64), (l.v832 as i64)]).wrapping_add(0_i64)).wrapping_add(((l.v832 as i64).wrapping_add(0_i64)))) as f64);
            l.v791 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if ((l.v813.wrapping_add(64_i64)) == 2_i64) { 289 } else { 291 });
        }
        289 => {
            return Some(265);
        }
        290 => {
            return Some(291);
        }
        291 => {
            return Some(292);
        }
        292 => {
            return Some(293);
        }
        293 => {
            return Some(294);
        }
        294 => {
            return Some(295);
        }
        295 => {
            return Some(296);
        }
        296 => {
            let _ = (((l.v788 as i64).wrapping_sub(144_i64)), 0_i64);
            let _ = (((l.v788 as i64).wrapping_sub(112_i64)), l.v804);
            let _ = (((l.v788 as i64).wrapping_sub(104_i64)), l.v803);
            let _ = (((l.v788 as i64).wrapping_sub(96_i64)), l.v804);
            let _ = (((l.v788 as i64).wrapping_sub(88_i64)), -1_i64);
            let _ = (((l.v788 as i64).wrapping_sub(80_i64)), (l.v918.wrapping_add(0_i64)));
            let _ = (((l.v788 as i64).wrapping_sub(72_i64)), ((l.v916 as i64).wrapping_add(0_i64)));
            let _ = (((l.v788 as i64).wrapping_sub(64_i64)), (l.n as i64));
            let _ = (((l.v788 as i64).wrapping_sub(56_i64)), (l.v920 as i64));
            let _ = (((l.v788 as i64).wrapping_sub(48_i64)), (l.v921 as i64));
            let _ = (((l.v788 as i64).wrapping_sub(40_i64)), (l.src.wrapping_add(0_i64)));
            let _ = (((l.v788 as i64).wrapping_sub(32_i64)), (l.v923 as i64));
            let _ = (((l.v788 as i64).wrapping_sub(24_i64)), (l.v811 as i64));
            let _ = (((l.v788 as i64).wrapping_sub(16_i64)), (l.v812 as i64));
            let _ = (((l.v788 as i64).wrapping_sub(8_i64)), (l.v791 as i64));
            let _ = ((l.v788 as i64), 0_i64);
            let _ = (((l.v788 as i64).wrapping_add(16_i64)), 0_i64);
            l.v788 = ((l.v788 as i64).wrapping_add(168_i64) as u64);
            l.v787 = (l.v787 as i64).wrapping_add(32_i64);
            return Some(if ((l.v51 as i64) != 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(154);
        }
        298 => {
            return Some(299);
        }
        299 => {
            let _ = ((l.v918.wrapping_add(0_i64)), 0_i64);
            return Some(300);
        }
        300 => {
            l.v855 = ((l.v918.wrapping_add(0_i64)) as u64);
            l.v856 = sub_177ccd0(&[0_i64, 8_i64]);
            return Some(if (l.v856 != 0_i64) { 301 } else { 304 });
        }
        301 => {
            l.v857 = l.v856;
            l.v858 = (l.v856.wrapping_add(8_i64));
            return Some(if (l.v857 != 4_i64) { 302 } else { 303 });
        }
        302 => {
            l.v858 = 0_i64;
            return Some(303);
        }
        303 => {
            return Some(305);
        }
        304 => {
            l.v858 = 0_i64;
            return Some(305);
        }
        305 => {
            l.ptr = (l.ptr.wrapping_add(32_i64));
            let _ = (0_i64.wrapping_add(0_i64));
            l.v859 = 0_i64;
            return Some(306);
        }
        306 => {
            return Some(if true { 307 } else { 432 });
        }
        307 => {
            return Some(if ((l.v859 == 0_i64) || (l.v859 == l.v804)) { 308 } else { 423 });
        }
        308 => {
            return Some(if ((l.v858 == 0_i64) || ({ let _ = ({ l.v859 = (l.v858.wrapping_add(8_i64)); (l.v859 as i64) }); ({ let _ = ({ l.v860 = (l.v858.wrapping_add(16_i64)); (l.v860 as i64) }); ({ let _ = ({ l.v804 = (l.v859.wrapping_add((32_i64.wrapping_mul(l.v860)))); (l.v804 as i64) }); (l.v860 == 0_i64) }) }) })) { 309 } else { 422 });
        }
        309 => {
            l.v862 = sub_177ccd0(&[("meshmiss_".as_ptr() as i64), 4_i64]);
            return Some(if (l.v862 == 0_i64) { 310 } else { 312 });
        }
        310 => {
            return Some(417);
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(if (l.v862 != 2_i64) { 313 } else { 315 });
        }
        313 => {
            return Some(417);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(if ((l.v862.wrapping_add(8_i64)) != 0_i64) { 316 } else { 318 });
        }
        316 => {
            return Some(417);
        }
        317 => {
            return Some(318);
        }
        318 => {
            l.v863 = ((l.v862.wrapping_add(16_i64)) as u64);
            l.v864 = sub_177ccd0(&[0_i64, 6_i64]);
            return Some(if ((l.v864 == 0_i64) || ((l.v864 != 4_i64) || ((l.v863 as i64) >= (l.v864.wrapping_add(24_i64))))) { 319 } else { 321 });
        }
        319 => {
            return Some(417);
        }
        _ => None,
    }
}

// split-helper 9/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part8(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v865 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v865 != 0_i64) { 322 } else { 325 });
        }
        322 => {
            l.v866 = (l.v865.wrapping_add(8_i64));
            return Some(if (l.v865 != 4_i64) { 323 } else { 324 });
        }
        323 => {
            l.v866 = 0_i64;
            return Some(324);
        }
        324 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), l.v866);
            return Some(326);
        }
        325 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(326);
        }
        326 => {
            l.v921 = (-4503599627370496_i64 as u128);
            l.v920 = (-4503599627370496_i64 as u128);
            l.n = (-4503599627370496_i64 as u128);
            l.v923 = (0_i64 as u128);
            l.v950 = (0_i64 as i128);
            let _ = (l.src, 0_i64);
            l.v867 = 0_i64;
            return Some(327);
        }
        327 => {
            return Some(if (2_i64 != 0_i64) { 328 } else { 407 });
        }
        328 => {
            return Some(if ((l.v867 != 0_i64) && (l.v867 != (l.v788 as i64))) { 329 } else { 405 });
        }
        329 => {
            return Some(330);
        }
        330 => {
            l.v867 = (l.v867 as i64).wrapping_add(32_i64);
            return Some(if (sub_177ccd0(&[0_i64, 10_i64]) != 0_i64) { 331 } else { 403 });
        }
        331 => {
            l.v868 = sub_177ccd0(&[0_i64, 8_i64]);
            return Some(if ((l.v868 != 0_i64) && ((l.v868 == 2_i64) && ((l.v868.wrapping_add(8_i64)) == 0_i64))) { 332 } else { 402 });
        }
        332 => {
            l.v869 = ((l.v868.wrapping_add(16_i64)) as u64);
            l.v870 = sub_177ccd0(&[0_i64, 9_i64]);
            return Some(if ((l.v870 != 0_i64) && ((l.v870 == 4_i64) && ((l.v869 as i64) < (l.v870.wrapping_add(24_i64))))) { 333 } else { 401 });
        }
        333 => {
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), ((l.v870.wrapping_add(16_i64)).wrapping_add((32_i64.wrapping_mul((l.v869 as i64))))));
            l.v871 = sub_177ccd0(&[0_i64, 3_i64]);
            return Some(if (l.v871 != 0_i64) { 334 } else { 337 });
        }
        334 => {
            l.v872 = (l.v871.wrapping_add(8_i64));
            return Some(if (l.v871 != 4_i64) { 335 } else { 336 });
        }
        335 => {
            l.v872 = 0_i64;
            return Some(336);
        }
        336 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.v872);
            return Some(338);
        }
        337 => {
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            return Some(338);
        }
        338 => {
            l.v873 = sub_177ccd0(&[0_i64, 3_i64]);
            return Some(if ((l.v873 != 0_i64) && (((l.dest.wrapping_add(0_i64)) != 0_i64) && (l.v873 == 4_i64))) { 339 } else { 400 });
        }
        339 => {
            l.v875 = (((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64)) as u64);
            return Some(if ((l.v875 as i64) != 0_i64) { 340 } else { 349 });
        }
        340 => {
            l.v876 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v876 == 2_i64) { 341 } else { 348 });
        }
        341 => {
            l.v877 = (l.v876.wrapping_add(8_i64));
            return Some(if (l.v877 == 2_i64) { 342 } else { 343 });
        }
        342 => {
            l.v874 = ((l.v876.wrapping_add(16_i64)) as i128);
            return Some(347);
        }
        343 => {
            return Some(if (l.v877 == 1_i64) { 344 } else { 345 });
        }
        344 => {
            let _ = (((l.v874 as i64).wrapping_add(0_i64)), (l.v876.wrapping_add(16_i64)));
            return Some(346);
        }
        345 => {
            l.v878 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v876.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v874 = (_mm_unpackhi_pd(&[(l.v878 as i64), (l.v878 as i64)]) as i128);
            let _ = (((l.v874 as i64).wrapping_add(0_i64)), (((l.v874 as i64).wrapping_add(0_i64)).wrapping_add(((l.v878 as i64).wrapping_add(0_i64)))));
            return Some(346);
        }
        346 => {
            return Some(347);
        }
        347 => {
            l.v879 = (_mm_cmpunord_sd(&[(l.v874 as i64), (l.v874 as i64)]) as i128);
            let _ = (((l.v880 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            let _ = (((l.v880 as i64).wrapping_add(0_i64)), fmin(&[l.src, ((l.v874 as i64).wrapping_add(0_i64))]));
            let _ = (l.src, _mm_or_pd(&[_mm_andn_pd(&[(l.v879 as i64), (l.v880 as i64)]), _mm_and_pd(&[(l.v879 as i64), l.src])]));
            return Some(348);
        }
        348 => {
            return Some(349);
        }
        349 => {
            l.v881 = ((l.v873.wrapping_add(24_i64)) as u64);
            return Some(if ((l.v881 as i64) != 0_i64) { 350 } else { 359 });
        }
        350 => {
            l.v882 = (l.v873.wrapping_add(16_i64));
            return Some(if (l.v882 == 2_i64) { 351 } else { 358 });
        }
        351 => {
            l.v883 = (l.v882.wrapping_add(8_i64));
            return Some(if (l.v883 == 2_i64) { 352 } else { 353 });
        }
        352 => {
            l.v884 = ((l.v882.wrapping_add(16_i64)) as i128);
            return Some(357);
        }
        353 => {
            return Some(if (l.v883 == 1_i64) { 354 } else { 355 });
        }
        354 => {
            l.v884 = (0_i64 as i128);
            let _ = (((l.v884 as i64).wrapping_add(0_i64)), (l.v882.wrapping_add(16_i64)));
            return Some(356);
        }
        355 => {
            l.v885 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v882.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v884 = (_mm_unpackhi_pd(&[(l.v885 as i64), (l.v885 as i64)]) as i128);
            let _ = (((l.v884 as i64).wrapping_add(0_i64)), (((l.v884 as i64).wrapping_add(0_i64)).wrapping_add(((l.v885 as i64).wrapping_add(0_i64)))));
            return Some(356);
        }
        356 => {
            return Some(357);
        }
        357 => {
            l.v886 = (_mm_cmpunord_sd(&[(l.v884 as i64), (l.v884 as i64)]) as i128);
            let _ = (((l.v887 as i64).wrapping_add(1_i64)), ((l.n as i64).wrapping_add(1_i64)));
            let _ = (((l.v887 as i64).wrapping_add(0_i64)), fmax(&[(l.n as i64), ((l.v884 as i64).wrapping_add(0_i64))]));
            l.n = (_mm_or_pd(&[_mm_andn_pd(&[(l.v886 as i64), (l.v887 as i64)]), _mm_and_pd(&[(l.v886 as i64), (l.n as i64)])]) as u128);
            return Some(358);
        }
        358 => {
            return Some(359);
        }
        359 => {
            return Some(if ((l.v875 as i64) >= 2_i64) { 360 } else { 369 });
        }
        _ => None,
    }
}

// split-helper 10/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part9(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andn_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    match pc {
        360 => {
            l.v888 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if ((l.v888.wrapping_add(32_i64)) == 2_i64) { 361 } else { 368 });
        }
        361 => {
            l.v889 = (l.v888.wrapping_add(40_i64));
            return Some(if (l.v889 != 0_i64) { 362 } else { 366 });
        }
        362 => {
            return Some(if (l.v889 == 1_i64) { 363 } else { 364 });
        }
        363 => {
            l.v890 = (0_i64 as i128);
            let _ = (((l.v890 as i64).wrapping_add(0_i64)), (l.v888.wrapping_add(48_i64)));
            return Some(365);
        }
        364 => {
            l.v890 = ((l.v888.wrapping_add(48_i64)) as i128);
            return Some(365);
        }
        365 => {
            return Some(367);
        }
        366 => {
            l.v891 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v888.wrapping_add(48_i64)), 0_i64]), 0_i64]) as i128);
            l.v890 = (_mm_unpackhi_pd(&[(l.v891 as i64), (l.v891 as i64)]) as i128);
            let _ = (((l.v890 as i64).wrapping_add(0_i64)), (((l.v890 as i64).wrapping_add(0_i64)).wrapping_add(((l.v891 as i64).wrapping_add(0_i64)))));
            return Some(367);
        }
        367 => {
            l.v892 = (_mm_cmpunord_sd(&[(l.v890 as i64), (l.v890 as i64)]) as i128);
            let _ = (((l.v893 as i64).wrapping_add(1_i64)), ((l.v950 as i64).wrapping_add(1_i64)));
            let _ = (((l.v893 as i64).wrapping_add(0_i64)), fmin(&[((l.v950 as i64).wrapping_add(0_i64)), ((l.v890 as i64).wrapping_add(0_i64))]));
            l.v950 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v892 as i64), (l.v893 as i64)]), _mm_and_pd(&[(l.v892 as i64), (l.v950 as i64)])]) as i128);
            return Some(368);
        }
        368 => {
            return Some(369);
        }
        369 => {
            return Some(if ((l.v881 as i64) >= 2_i64) { 370 } else { 379 });
        }
        370 => {
            l.v894 = (l.v873.wrapping_add(16_i64));
            return Some(if ((l.v894.wrapping_add(32_i64)) == 2_i64) { 371 } else { 378 });
        }
        371 => {
            l.v895 = (l.v894.wrapping_add(40_i64));
            return Some(if (l.v895 != 0_i64) { 372 } else { 376 });
        }
        372 => {
            return Some(if (l.v895 == 1_i64) { 373 } else { 374 });
        }
        373 => {
            l.v896 = (0_i64 as i128);
            let _ = (((l.v896 as i64).wrapping_add(0_i64)), (l.v894.wrapping_add(48_i64)));
            return Some(375);
        }
        374 => {
            l.v896 = ((l.v894.wrapping_add(48_i64)) as i128);
            return Some(375);
        }
        375 => {
            return Some(377);
        }
        376 => {
            l.v897 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v894.wrapping_add(48_i64)), 0_i64]), 0_i64]) as i128);
            l.v896 = (_mm_unpackhi_pd(&[(l.v897 as i64), (l.v897 as i64)]) as i128);
            let _ = (((l.v896 as i64).wrapping_add(0_i64)), (((l.v896 as i64).wrapping_add(0_i64)).wrapping_add(((l.v897 as i64).wrapping_add(0_i64)))));
            return Some(377);
        }
        377 => {
            l.v898 = (_mm_cmpunord_sd(&[(l.v896 as i64), (l.v896 as i64)]) as i128);
            let _ = (((l.v899 as i64).wrapping_add(1_i64)), ((l.v920 as i64).wrapping_add(1_i64)));
            let _ = (((l.v899 as i64).wrapping_add(0_i64)), fmax(&[(l.v920 as i64), ((l.v896 as i64).wrapping_add(0_i64))]));
            l.v920 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v898 as i64), (l.v899 as i64)]), _mm_and_pd(&[(l.v898 as i64), (l.v920 as i64)])]) as u128);
            return Some(378);
        }
        378 => {
            return Some(379);
        }
        379 => {
            return Some(if ((l.v875 as i64) >= 3_i64) { 380 } else { 389 });
        }
        380 => {
            l.v900 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if ((l.v900.wrapping_add(64_i64)) == 2_i64) { 381 } else { 388 });
        }
        381 => {
            l.v901 = (l.v900.wrapping_add(72_i64));
            return Some(if (l.v901 != 0_i64) { 382 } else { 386 });
        }
        382 => {
            return Some(if (l.v901 == 1_i64) { 383 } else { 384 });
        }
        383 => {
            l.v902 = (0_i64 as i128);
            let _ = (((l.v902 as i64).wrapping_add(0_i64)), (l.v900.wrapping_add(80_i64)));
            return Some(385);
        }
        384 => {
            l.v902 = ((l.v900.wrapping_add(80_i64)) as i128);
            return Some(385);
        }
        385 => {
            return Some(387);
        }
        386 => {
            l.v903 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v900.wrapping_add(80_i64)), 0_i64]), 0_i64]) as i128);
            l.v902 = (_mm_unpackhi_pd(&[(l.v903 as i64), (l.v903 as i64)]) as i128);
            let _ = (((l.v902 as i64).wrapping_add(0_i64)), (((l.v902 as i64).wrapping_add(0_i64)).wrapping_add(((l.v903 as i64).wrapping_add(0_i64)))));
            return Some(387);
        }
        387 => {
            l.v904 = (_mm_cmpunord_sd(&[(l.v902 as i64), (l.v902 as i64)]) as i128);
            let _ = (((l.v905 as i64).wrapping_add(1_i64)), ((l.v923 as i64).wrapping_add(1_i64)));
            let _ = (((l.v905 as i64).wrapping_add(0_i64)), fmin(&[(l.v923 as i64), ((l.v902 as i64).wrapping_add(0_i64))]));
            l.v923 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v904 as i64), (l.v905 as i64)]), _mm_and_pd(&[(l.v904 as i64), (l.v923 as i64)])]) as u128);
            return Some(388);
        }
        388 => {
            return Some(389);
        }
        389 => {
            return Some(if ((l.v881 as i64) >= 3_i64) { 390 } else { 399 });
        }
        390 => {
            l.v906 = (l.v873.wrapping_add(16_i64));
            return Some(if ((l.v906.wrapping_add(64_i64)) == 2_i64) { 391 } else { 398 });
        }
        391 => {
            l.v907 = (l.v906.wrapping_add(72_i64));
            return Some(if (l.v907 != 0_i64) { 392 } else { 396 });
        }
        392 => {
            return Some(if (l.v907 == 1_i64) { 393 } else { 394 });
        }
        393 => {
            l.v908 = (0_i64 as i128);
            let _ = (((l.v908 as i64).wrapping_add(0_i64)), (l.v906.wrapping_add(80_i64)));
            return Some(395);
        }
        394 => {
            l.v908 = ((l.v906.wrapping_add(80_i64)) as i128);
            return Some(395);
        }
        395 => {
            return Some(397);
        }
        396 => {
            l.v909 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v906.wrapping_add(80_i64)), 0_i64]), 0_i64]) as i128);
            l.v908 = (_mm_unpackhi_pd(&[(l.v909 as i64), (l.v909 as i64)]) as i128);
            let _ = (((l.v908 as i64).wrapping_add(0_i64)), (((l.v908 as i64).wrapping_add(0_i64)).wrapping_add(((l.v909 as i64).wrapping_add(0_i64)))));
            return Some(397);
        }
        397 => {
            l.v910 = (_mm_cmpunord_sd(&[(l.v908 as i64), (l.v908 as i64)]) as i128);
            let _ = (((l.v911 as i64).wrapping_add(1_i64)), ((l.v921 as i64).wrapping_add(1_i64)));
            let _ = (((l.v911 as i64).wrapping_add(0_i64)), fmax(&[(l.v921 as i64), ((l.v908 as i64).wrapping_add(0_i64))]));
            l.v921 = (_mm_or_pd(&[_mm_andn_pd(&[(l.v910 as i64), (l.v911 as i64)]), _mm_and_pd(&[(l.v910 as i64), (l.v921 as i64)])]) as u128);
            return Some(398);
        }
        398 => {
            return Some(399);
        }
        399 => {
            return Some(400);
        }
        _ => None,
    }
}

// split-helper 11/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part10(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        400 => {
            return Some(401);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            return Some(327);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(407);
        }
        406 => {
            return Some(327);
        }
        407 => {
            return Some(if (((l.v916 as i64).wrapping_add(0_i64)) != 0_i64) { 408 } else { 412 });
        }
        408 => {
            l.v867 = (((l.v916 as i64).wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v788 = ((l.v867.wrapping_add((32_i64.wrapping_mul((((l.v916 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)))))) as u64);
            return Some(if ((((l.v916 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)) != 0_i64) { 409 } else { 411 });
        }
        409 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(330);
        }
        410 => {
            return Some(411);
        }
        411 => {
            return Some(412);
        }
        412 => {
            return Some(if ((l.n as i64) >= l.src) { 413 } else { 416 });
        }
        413 => {
            return Some(if ((l.v855 as i64) >= (l.v51 as i64)) { 414 } else { 415 });
        }
        414 => {
            let _ = sub_172658(&[(l.v855 as i64), (l.v51 as i64), 0_i64]);
            return Some(415);
        }
        415 => {
            l.v850 = ((((l.v923 as i64).wrapping_add((l.v921 as i64))).wrapping_mul(((0.5_f64).to_bits() as i64))) as f64);
            let _ = (((l.v851 as i64).wrapping_add(1_i64)), ((l.v950 as i64).wrapping_add(1_i64)));
            l.v852 = (((l.v950 as i64).wrapping_add(0_i64)) as f64);
            let _ = (((l.v851 as i64).wrapping_add(0_i64)), (((l.v950 as i64).wrapping_add(0_i64)).wrapping_add((l.v920 as i64))));
            let _ = (((l.v853 as i64).wrapping_add(1_i64)), (l.src.wrapping_add(1_i64)));
            let _ = (((l.v853 as i64).wrapping_add(0_i64)), (l.src.wrapping_add((l.n as i64))));
            l.v854 = (168_i64.wrapping_mul((l.v855 as i64)));
            let _ = (((l.v930 as i64).wrapping_add((l.v854.wrapping_add(144_i64)))), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v853 as i64), (l.v851 as i64)]), 0_i64]));
            let _ = (((l.v930 as i64).wrapping_add((l.v854.wrapping_add(160_i64)))), (l.v850 as i64));
            let _ = (((l.v930 as i64).wrapping_add(l.v854)), 1_i64);
            let _ = (((l.v930 as i64).wrapping_add((l.v854.wrapping_add(8_i64)))), ((l.n as i64).wrapping_sub(l.src)));
            let _ = (((l.v930 as i64).wrapping_add((l.v854.wrapping_add(16_i64)))), ((l.v920 as i64).wrapping_sub((l.v852 as i64))));
            let _ = (((l.v930 as i64).wrapping_add((l.v854.wrapping_add(24_i64)))), ((l.v921 as i64).wrapping_sub((l.v923 as i64))));
            return Some(416);
        }
        416 => {
            return Some(417);
        }
        417 => {
            return Some(if (l.ptr == ((l.v939 as i64).wrapping_add(0_i64))) { 418 } else { 420 });
        }
        418 => {
            return Some(507);
        }
        419 => {
            return Some(420);
        }
        420 => {
            return Some(300);
        }
        421 => {
            return Some(422);
        }
        422 => {
            l.v858 = 0_i64;
            return Some(423);
        }
        423 => {
            return Some(if ((l.v859 == 2_i64) && ((l.v859.wrapping_add(8_i64)) == 0_i64)) { 424 } else { 430 });
        }
        424 => {
            l.v861 = ((l.v859.wrapping_add(16_i64)) as u64);
            l.v859 = (l.v859 as i64).wrapping_add(32_i64);
            return Some(if ((l.v861 as i64) < (l.v51 as i64)) { 425 } else { 429 });
        }
        425 => {
            return Some(if ((l.v861 as i64) >= (l.v51 as i64)) { 426 } else { 428 });
        }
        426 => {
            return Some(201);
        }
        427 => {
            return Some(428);
        }
        428 => {
            let _ = (((l.v930 as i64).wrapping_add(((168_i64.wrapping_mul((l.v861 as i64))).wrapping_add(56_i64)))), (l.v855 as i64));
            return Some(429);
        }
        429 => {
            return Some(431);
        }
        430 => {
            l.v859 = (l.v859 as i64).wrapping_add(32_i64);
            return Some(431);
        }
        431 => {
            return Some(306);
        }
        432 => {
            return Some(433);
        }
        433 => {
            l.v798 = ((l.v795.wrapping_add(464_i64)) as i128);
            return Some(434);
        }
        434 => {
            l.n = ((l.v798 as i64) as u128);
            return Some(192);
        }
        435 => {
            return Some(436);
        }
        436 => {
            return Some(437);
        }
        437 => {
            return Some(442);
        }
        438 => {
            return Some(if ((l.v795.wrapping_add(416_i64)) == 2_i64) { 439 } else { 441 });
        }
        439 => {
            return Some(172);
        }
        _ => None,
    }
}

// split-helper 12/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part11(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(441);
        }
        441 => {
            return Some(442);
        }
        442 => {
            l.n = (0_i64 as u128);
            return Some(if ((l.v795.wrapping_add(448_i64)) == 2_i64) { 443 } else { 445 });
        }
        443 => {
            return Some(186);
        }
        444 => {
            return Some(445);
        }
        445 => {
            return Some(192);
        }
        446 => {
            return Some(447);
        }
        447 => {
            return Some(448);
        }
        448 => {
            l.v798 = (0_i64 as i128);
            let _ = (l.v918, 0_i64);
            return Some(if (l.v794 == 4_i64) { 449 } else { 496 });
        }
        449 => {
            l.v916 = (0_i64 as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v794.wrapping_add(24_i64)) < 3_i64) { 450 } else { 452 });
        }
        450 => {
            return Some(192);
        }
        451 => {
            return Some(452);
        }
        452 => {
            l.v799 = (l.v794.wrapping_add(16_i64));
            l.v916 = (0_i64 as i128);
            let _ = (l.v918, 0_i64);
            return Some(if (l.v799 == 2_i64) { 453 } else { 480 });
        }
        453 => {
            l.v800 = (l.v799.wrapping_add(8_i64));
            return Some(if (l.v800 == 2_i64) { 454 } else { 459 });
        }
        454 => {
            l.v801 = ((l.v799.wrapping_add(16_i64)) as i128);
            return Some(455);
        }
        455 => {
            let _ = (l.v918, (l.v801 as i64));
            return Some(if ((l.v799.wrapping_add(32_i64)) == 2_i64) { 456 } else { 458 });
        }
        456 => {
            return Some(464);
        }
        457 => {
            return Some(458);
        }
        458 => {
            return Some(479);
        }
        459 => {
            return Some(if (l.v800 == 1_i64) { 460 } else { 462 });
        }
        460 => {
            l.v801 = (0_i64 as i128);
            let _ = ((l.v801 as i64), (l.v799.wrapping_add(16_i64)));
            return Some(455);
        }
        461 => {
            return Some(462);
        }
        462 => {
            l.v820 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v799.wrapping_add(16_i64)), 0_i64]), 0_i64]) as i128);
            l.v821 = (_mm_unpackhi_pd(&[(l.v820 as i64), (l.v820 as i64)]) as i128);
            let _ = (((l.v821 as i64).wrapping_add(0_i64)), (((l.v821 as i64).wrapping_add(0_i64)).wrapping_add(((l.v820 as i64).wrapping_add(0_i64)))));
            let _ = (l.v918, (l.v821 as i64));
            return Some(if ((l.v799.wrapping_add(32_i64)) == 2_i64) { 463 } else { 478 });
        }
        463 => {
            return Some(464);
        }
        464 => {
            l.v815 = (l.v799.wrapping_add(40_i64));
            return Some(if (l.v815 != 0_i64) { 465 } else { 472 });
        }
        465 => {
            return Some(if (l.v815 == 1_i64) { 466 } else { 467 });
        }
        466 => {
            l.v816 = (0_i64 as i128);
            let _ = (((l.v816 as i64).wrapping_add(0_i64)), (l.v799.wrapping_add(48_i64)));
            return Some(468);
        }
        467 => {
            l.v816 = ((l.v799.wrapping_add(48_i64)) as i128);
            return Some(468);
        }
        468 => {
            l.v916 = ((l.v816 as i64) as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v799.wrapping_add(64_i64)) != 2_i64) { 469 } else { 471 });
        }
        469 => {
            return Some(192);
        }
        470 => {
            return Some(471);
        }
        471 => {
            return Some(476);
        }
        472 => {
            l.v822 = (_mm_sub_pd(&[_mm_unpacklo_ps(&[(l.v799.wrapping_add(48_i64)), 0_i64]), 0_i64]) as i128);
            l.v823 = (_mm_unpackhi_pd(&[(l.v822 as i64), (l.v822 as i64)]) as i128);
            let _ = (((l.v823 as i64).wrapping_add(0_i64)), (((l.v823 as i64).wrapping_add(0_i64)).wrapping_add(((l.v822 as i64).wrapping_add(0_i64)))));
            l.v916 = ((l.v823 as i64) as i128);
            l.n = (0_i64 as u128);
            return Some(if ((l.v799.wrapping_add(64_i64)) != 2_i64) { 473 } else { 475 });
        }
        473 => {
            return Some(192);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(488);
        }
        477 => {
            return Some(478);
        }
        478 => {
            return Some(479);
        }
        479 => {
            return Some(484);
        }
        _ => None,
    }
}

// split-helper 13/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part12(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(if ((l.v799.wrapping_add(32_i64)) == 2_i64) { 481 } else { 483 });
        }
        481 => {
            return Some(464);
        }
        482 => {
            return Some(483);
        }
        483 => {
            return Some(484);
        }
        484 => {
            l.n = (0_i64 as u128);
            return Some(if ((l.v799.wrapping_add(64_i64)) != 2_i64) { 485 } else { 487 });
        }
        485 => {
            return Some(192);
        }
        486 => {
            return Some(487);
        }
        487 => {
            return Some(488);
        }
        488 => {
            l.v824 = (l.v799.wrapping_add(72_i64));
            return Some(if (l.v824 == 0_i64) { 489 } else { 491 });
        }
        489 => {
            l.v825 = ((l.v799.wrapping_add(80_i64)) as i128);
            return Some(191);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(if (l.v824 == 1_i64) { 492 } else { 493 });
        }
        492 => {
            l.v798 = (0_i64 as i128);
            let _ = (((l.v798 as i64).wrapping_add(0_i64)), (l.v799.wrapping_add(80_i64)));
            return Some(494);
        }
        493 => {
            l.v798 = ((l.v799.wrapping_add(80_i64)) as i128);
            return Some(494);
        }
        494 => {
            return Some(434);
        }
        495 => {
            return Some(496);
        }
        496 => {
            return Some(501);
        }
        497 => {
            l.v794 = sub_177ccd0(&[0_i64, 11_i64]);
            return Some(if (l.v794 != 0_i64) { 498 } else { 500 });
        }
        498 => {
            return Some(448);
        }
        499 => {
            return Some(500);
        }
        500 => {
            l.v798 = (0_i64 as i128);
            let _ = (l.v918, 0_i64);
            return Some(501);
        }
        501 => {
            return Some(503);
        }
        502 => {
            return Some(154);
        }
        503 => {
            l.v916 = ((l.v798 as i64) as i128);
            return Some(434);
        }
        504 => {
            return Some(505);
        }
        505 => {
            l.v51 = (0_i64 as u64);
            return Some(506);
        }
        506 => {
            return Some(507);
        }
        507 => {
            l.v962 = ((l.v51 as i64) as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 508 } else { 509 });
        }
        508 => {
            let _ = ((l.v54 as i64), __readfsqword(&[4294967272_i64]));
            let _ = (((l.v54 as i64).wrapping_add(1_i64)), __readfsqword(&[4294967280_i64]));
            return Some(510);
        }
        509 => {
            let _ = ((l.v54 as i64), sub_1846ab0(&[]));
            let _ = __writefsqword(&[4294967280_i64, ((l.v54 as i64).wrapping_add(1_i64))]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(510);
        }
        510 => {
            l.v55 = (l.v917.wrapping_add(0_i64));
            let _ = __writefsqword(&[4294967272_i64, ((l.v54 as i64).wrapping_add(1_i64))]);
            let _ = (0_i64, 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_load_si128(&[(0_i64.wrapping_add(1_i64))]));
            l.v952 = ((l.v54 as i64) as i128);
            return Some(if ((l.v915 != 5_i64) || ((l.v917.wrapping_add(0_i64)) == 0_i64)) { 511 } else { 516 });
        }
        511 => {
            l.v56 = 0_i64;
            return Some(if (l.v924 == -1_i64) { 512 } else { 514 });
        }
        512 => {
            return Some(528);
        }
        513 => {
            return Some(514);
        }
        514 => {
            return Some(1234);
        }
        515 => {
            return Some(516);
        }
        516 => {
            return Some(517);
        }
        517 => {
            return Some(if (2_i64 != 0_i64) { 518 } else { 1220 });
        }
        518 => {
            l.v58 = (l.v55.wrapping_add(180_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), l.v55);
            l.ptr = (l.v55.wrapping_add(313_i64));
            l.v59 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ptr))));
            l.v60 = -1_i64;
            return Some(519);
        }
        519 => {
            return Some(if (l.v59 == 0_i64) { 520 } else { 1218 });
        }
        _ => None,
    }
}

// split-helper 14/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part13(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            l.v60 = l.ptr;
            return Some(521);
        }
        521 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 522 } else { 524 });
        }
        522 => {
            l.v55 = ((l.v917.wrapping_add(0_i64)).wrapping_add((l.v60.wrapping_add(79_i64))));
            return Some(517);
        }
        523 => {
            return Some(524);
        }
        524 => {
            l.v56 = 0_i64;
            return Some(if (l.v924 != -1_i64) { 525 } else { 527 });
        }
        525 => {
            return Some(1234);
        }
        526 => {
            return Some(527);
        }
        527 => {
            return Some(528);
        }
        528 => {
            return Some(if (l.v56 != 0_i64) { 529 } else { 532 });
        }
        529 => {
            l.v68 = 0_i64;
            return Some(if (l.v56 == 4_i64) { 530 } else { 531 });
        }
        530 => {
            l.v68 = (l.v56.wrapping_add(8_i64));
            return Some(531);
        }
        531 => {
            return Some(533);
        }
        532 => {
            l.v68 = 0_i64;
            return Some(533);
        }
        533 => {
            l.v278 = 0_i64;
            l.v279 = 0_i64;
            return Some(534);
        }
        534 => {
            return Some(if ((l.v279 != 0_i64) && (l.v279 != l.v56)) { 535 } else { 537 });
        }
        535 => {
            let _ = ((l.v918.wrapping_add(0_i64)), l.v56);
            l.v913 = (l.v68 as u64);
            return Some(540);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(if (l.v68 != 0_i64) { 538 } else { 600 });
        }
        538 => {
            l.v280 = (l.v68.wrapping_add(2_i64));
            return Some(if (l.v280 != 0_i64) { 539 } else { 599 });
        }
        539 => {
            l.v279 = (l.v68.wrapping_add(1_i64));
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v279.wrapping_add((4_i64.wrapping_mul(l.v280)))));
            l.v913 = (0_i64 as u64);
            return Some(540);
        }
        540 => {
            l.ptr = l.v278;
            let _ = ((0_i64.wrapping_add(0_i64)), l.v278);
            return Some(if ((l.v279 != 5_i64) || (({ l.v281 = (l.v279.wrapping_add(1_i64)); (l.v281 as i64) }) == 0_i64)) { 541 } else { 547 });
        }
        541 => {
            return Some(542);
        }
        542 => {
            let _ = ((l.v959.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v953, 0_i64, l.v959]);
            return Some(if (__readfsbyte(&[4294967288_i64]) != 1_i64) { 543 } else { 545 });
        }
        543 => {
            return Some(573);
        }
        544 => {
            return Some(545);
        }
        545 => {
            return Some(576);
        }
        546 => {
            return Some(547);
        }
        547 => {
            let _ = ((l.v917.wrapping_add(0_i64)), l.v279);
            l.v282 = (l.v279.wrapping_add(2_i64));
            return Some(548);
        }
        548 => {
            return Some(if true { 549 } else { 598 });
        }
        549 => {
            l.v283 = (l.v281.wrapping_add(360_i64));
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), (l.v281.wrapping_add(626_i64)));
            l.v284 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v916 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v285 = -1_i64;
            return Some(550);
        }
        550 => {
            return Some(if (l.v284 == 0_i64) { 551 } else { 553 });
        }
        551 => {
            l.v285 = ((l.v916 as i64).wrapping_add(0_i64));
            return Some(594);
        }
        552 => {
            return Some(553);
        }
        553 => {
            l.v286 = (l.v283.wrapping_add(24_i64));
            l.v287 = ((l.v283.wrapping_add(16_i64)) as u64);
            l.v288 = (((l.v287 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v287 as i64) >= 4_i64) { 554 } else { 555 });
        }
        554 => {
            l.v287 = (4_i64 as u64);
            return Some(555);
        }
        555 => {
            l.v289 = ((l.v288 as i64).wrapping_neg());
            l.v290 = (memcmp(&[0_i64, (l.v283.wrapping_add(8_i64)), (l.v287 as i64)]) as i32);
            return Some(if ((l.v290 as i64) != 0_i64) { 556 } else { 557 });
        }
        556 => {
            l.v289 = (l.v290 as i64);
            return Some(557);
        }
        557 => {
            l.v291 = (((if (l.v289 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v289 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v285 = (l.v285 as i64).wrapping_add(1_i64) as i64;
            l.v284 = (l.v284 as i64).wrapping_sub(24_i64);
            l.v283 = l.v286;
            return Some(if ((l.v291 as i64) == 1_i64) { 550 } else { 558 });
        }
        558 => {
            return Some(if ((l.v291 as i64) == 0_i64) { 559 } else { 593 });
        }
        559 => {
            l.v292 = (32_i64.wrapping_mul(l.v285));
            l.v279 = (l.v917.wrapping_add(0_i64));
            return Some(if ((l.v281.wrapping_add(l.v292)) != 3_i64) { 560 } else { 562 });
        }
        _ => None,
    }
}

// split-helper 15/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part14(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(542);
        }
        561 => {
            return Some(562);
        }
        562 => {
            l.v20 = (l.v281.wrapping_add((l.v292.wrapping_add(24_i64))));
            return Some(if (l.v20 < 0_i64) { 563 } else { 565 });
        }
        563 => {
            return Some(1714);
        }
        564 => {
            return Some(565);
        }
        565 => {
            return Some(if (l.v20 == ((0.0_f64).to_bits() as i64)) { 566 } else { 567 });
        }
        566 => {
            l.v295 = (0_i64.wrapping_add(1_i64));
            return Some(571);
        }
        567 => {
            l.v293 = (l.v281.wrapping_add((l.v292.wrapping_add(16_i64))));
            l.v294 = malloc(&[(l.v281.wrapping_add((l.v292.wrapping_add(24_i64))))]);
            return Some(if (l.v294 == 0_i64) { 568 } else { 570 });
        }
        568 => {
            return Some(1710);
        }
        569 => {
            return Some(570);
        }
        570 => {
            l.v295 = l.v294;
            let _ = memcpy(&[l.v294, l.v293, l.v20]);
            return Some(571);
        }
        571 => {
            l.v953 = l.v20;
            l.v954 = l.v295;
            l.v955 = (l.v20 as u64);
            return Some(if (__readfsbyte(&[4294967288_i64]) != 1_i64) { 572 } else { 575 });
        }
        572 => {
            return Some(573);
        }
        573 => {
            l.v296 = sub_1846ab0(&[]);
            let _ = __writefsqword(&[4294967280_i64, (l.v297 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(577);
        }
        574 => {
            return Some(575);
        }
        575 => {
            return Some(576);
        }
        576 => {
            l.v296 = __readfsqword(&[4294967272_i64]);
            l.v297 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(577);
        }
        577 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v296.wrapping_add(1_i64))]);
            let _ = ((l.v959.wrapping_add(6_i64)), 0_i64);
            let _ = (l.v959, 0_i64);
            let _ = ((l.v959.wrapping_add(2_i64)), _mm_load_si128(&[(0_i64.wrapping_add(1_i64))]));
            let _ = ((l.v959.wrapping_add(4_i64)), l.v296);
            let _ = ((l.v959.wrapping_add(5_i64)), (l.v297 as i64));
            let _ = sub_585630(&[0_i64, 0_i64, l.v953, l.v959]);
            l.v299 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 578 } else { 591 });
        }
        578 => {
            l.v300 = (0_i64.wrapping_add(1_i64));
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 579 } else { 590 });
        }
        579 => {
            let _ = ((l.v917.wrapping_add(0_i64)), l.v279);
            l.v301 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 580 } else { 587 });
        }
        580 => {
            l.v302 = ((0_i64.wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(0_i64.wrapping_add(0_i64))])])));
            l.v304 = (0_i64.wrapping_add(0_i64));
            return Some(581);
        }
        581 => {
            return Some(582);
        }
        582 => {
            return Some(if (0_i64 == 0_i64) { 583 } else { 585 });
        }
        583 => {
            l.si128 = (_mm_load_si128(&[l.v302]) as i128);
            l.v304 = (l.v304 as i64).wrapping_sub(3968_i64);
            l.v302 = (l.v302 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.si128 as i64)]));
            return Some(582);
        }
        584 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(582);
        }
        585 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v305 = ((0_i64 & (0_i64.wrapping_sub(1_i64))) as i32);
            let _ = sub_585950(&[(l.v304.wrapping_sub(((248_i64.wrapping_mul(0_i64)).wrapping_sub(248_i64))))]);
            let _ = (0_i64, (l.v305 as i64));
            l.v301 = (l.v301 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v301 != 0_i64) { 581 } else { 586 });
        }
        586 => {
            return Some(587);
        }
        587 => {
            l.v307 = (((248_i64.wrapping_mul(l.v300)) & -16_i64) as u64);
            l.v279 = (l.v917.wrapping_add(0_i64));
            return Some(if (((l.v307 as i64).wrapping_add(l.v300)) != -273_i64) { 588 } else { 589 });
        }
        588 => {
            let _ = free(&[(l.v299.wrapping_sub(((l.v307 as i64).wrapping_sub(256_i64))))]);
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            return Some(591);
        }
        591 => {
            l.v279 = (l.v279 as i64).wrapping_add(4_i64);
            l.v278 = (l.ptr.wrapping_add(1_i64));
            l.v68 = (l.v913 as i64);
            l.v56 = (l.v918.wrapping_add(0_i64));
            return Some(534);
        }
        592 => {
            return Some(593);
        }
        593 => {
            return Some(594);
        }
        594 => {
            l.v279 = (l.v917.wrapping_add(0_i64));
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 595 } else { 597 });
        }
        595 => {
            return Some(542);
        }
        596 => {
            return Some(597);
        }
        597 => {
            l.v281 = (l.v281.wrapping_add(((8_i64.wrapping_mul(l.v285)).wrapping_add(632_i64))));
            return Some(548);
        }
        598 => {
            return Some(599);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part15(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585d20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(601);
        }
        601 => {
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 602 } else { 603 });
        }
        602 => {
            l.v308 = __readfsqword(&[4294967272_i64]);
            l.v309 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(604);
        }
        603 => {
            l.v308 = sub_1846ab0(&[]);
            let _ = __writefsqword(&[4294967280_i64, (l.v309 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(604);
        }
        604 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v308.wrapping_add(1_i64))]);
            let _ = (l.v959, 0_i64);
            let _ = ((l.v959.wrapping_add(2_i64)), _mm_load_si128(&[(0_i64.wrapping_add(1_i64))]));
            let _ = ((l.v959.wrapping_add(4_i64)), l.v308);
            let _ = ((l.v959.wrapping_add(5_i64)), (l.v309 as i64));
            return Some(if ((l.v962 as i64) != 0_i64) { 605 } else { 636 });
        }
        605 => {
            l.v310 = (l.v930 as i64);
            l.v311 = (((l.v930 as i64).wrapping_add((168_i64.wrapping_mul((l.v962 as i64))))) as u64);
            l.v312 = 0_i64;
            return Some(606);
        }
        606 => {
            l.v9 = ((l.v310.wrapping_add(48_i64)) as u64);
            return Some(if ((l.v9 as i64) != 0_i64) { 607 } else { 619 });
        }
        607 => {
            l.v321 = (l.v310.wrapping_add(40_i64));
            l.v322 = malloc(&[(l.v310.wrapping_add(48_i64))]);
            return Some(if (l.v322 == 0_i64) { 608 } else { 610 });
        }
        608 => {
            return Some(17);
        }
        609 => {
            return Some(610);
        }
        610 => {
            l.v323 = l.v322;
            let _ = memcpy(&[l.v322, l.v321, (l.v9 as i64)]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v9 as i64));
            let _ = ((0_i64.wrapping_add(1_i64)), l.v323);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v9 as i64));
            let _ = sub_585d20(&[0_i64, l.v959, 0_i64]);
            l.v324 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 611 } else { 618 });
        }
        611 => {
            l.v325 = (0_i64.wrapping_add(3_i64));
            l.v326 = (0_i64.wrapping_add(3_i64));
            l.v327 = ((0_i64.wrapping_add(3_i64)).wrapping_add(8_i64));
            l.v313 = (((l.v935 as i64) & l.v327) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((0_i64.wrapping_add(3_i64)).wrapping_add(((l.v935 as i64) & l.v327)))])]));
            return Some(if (0_i64 == 0_i64) { 612 } else { 615 });
        }
        612 => {
            l.v315 = 16_i64;
            return Some(613);
        }
        613 => {
            l.v313 = ((l.v327 & (l.v315.wrapping_add((l.v313 as i64)))) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v326.wrapping_add((l.v313 as i64)))])]));
            l.v315 = (l.v315 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 613 } else { 614 });
        }
        614 => {
            return Some(615);
        }
        615 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v327 & ((l.v313 as i64).wrapping_add(0_i64))));
            l.v317 = ((l.v326.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v317 as i64) >= 0_i64) { 616 } else { 617 });
        }
        616 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v326])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v317 = ((l.v326.wrapping_add(0_i64)) as i8);
            return Some(617);
        }
        617 => {
            l.v318 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v319 = (((l.v935 as i64).wrapping_shr((57_i64 as u32))) as u64);
            let _ = ((l.v326.wrapping_add(0_i64)), ((l.v935 as i64).wrapping_shr((57_i64 as u32))));
            let _ = (((l.v326.wrapping_add(1_i64)).wrapping_add((l.v327 & (0_i64.wrapping_sub(16_i64))))), (l.v319 as i64));
            l.v320 = (l.v326.wrapping_add((-2_i64.wrapping_mul(0_i64))));
            let _ = (((l.v320.wrapping_add(-2_i64)).wrapping_add(0_i64)), l.v324);
            let _ = ((l.v320.wrapping_sub(24_i64)), (l.v318 as i64));
            let _ = (((l.v320.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v312);
            let _ = ((l.v325.wrapping_add(1_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v325.wrapping_add(1_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v317 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(618);
        }
        618 => {
            return Some(619);
        }
        619 => {
            l.v310 = (l.v310 as i64).wrapping_add(168_i64);
            l.v312 = (l.v312 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v310 != (l.v311 as i64)) { 606 } else { 620 });
        }
        620 => {
            l.v329 = 0_i64;
            l.v330 = (l.v930 as i64);
            return Some(621);
        }
        621 => {
            let _ = sub_585a20(&[l.v967, (l.v330.wrapping_add(40_i64)), (l.v330.wrapping_add(48_i64))]);
            return Some(if ((l.v969 as i64) != 0_i64) { 622 } else { 631 });
        }
        622 => {
            let _ = sub_585d20(&[0_i64, l.v959, l.v967]);
            l.v339 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 623 } else { 630 });
        }
        623 => {
            l.v340 = (0_i64.wrapping_add(3_i64));
            l.v341 = (0_i64.wrapping_add(3_i64));
            l.v342 = ((0_i64.wrapping_add(3_i64)).wrapping_add(8_i64));
            l.v331 = (((l.v935 as i64) & l.v342) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((0_i64.wrapping_add(3_i64)).wrapping_add(((l.v935 as i64) & l.v342)))])]));
            return Some(if (0_i64 == 0_i64) { 624 } else { 627 });
        }
        624 => {
            l.v333 = 16_i64;
            return Some(625);
        }
        625 => {
            l.v331 = ((l.v342 & (l.v333.wrapping_add((l.v331 as i64)))) as u64);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[(l.v341.wrapping_add((l.v331 as i64)))])]));
            l.v333 = (l.v333 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 625 } else { 626 });
        }
        626 => {
            return Some(627);
        }
        627 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (l.v342 & ((l.v331 as i64).wrapping_add(0_i64))));
            l.v335 = ((l.v341.wrapping_add(0_i64)) as i8);
            return Some(if ((l.v335 as i64) >= 0_i64) { 628 } else { 629 });
        }
        628 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[l.v341])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v335 = ((l.v341.wrapping_add(0_i64)) as i8);
            return Some(629);
        }
        629 => {
            l.v336 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v337 = (((l.v935 as i64).wrapping_shr((57_i64 as u32))) as u64);
            let _ = ((l.v341.wrapping_add(0_i64)), ((l.v935 as i64).wrapping_shr((57_i64 as u32))));
            let _ = (((l.v341.wrapping_add(1_i64)).wrapping_add((l.v342 & (0_i64.wrapping_sub(16_i64))))), (l.v337 as i64));
            l.v338 = (l.v341.wrapping_add((-2_i64.wrapping_mul(0_i64))));
            let _ = (((l.v338.wrapping_add(-2_i64)).wrapping_add(0_i64)), l.v339);
            let _ = ((l.v338.wrapping_sub(24_i64)), (l.v336 as i64));
            let _ = (((l.v338.wrapping_add(-1_i64)).wrapping_add(1_i64)), l.v329);
            let _ = ((l.v340.wrapping_add(1_i64)), _mm_sub_epi64(&[_mm_loadu_si128(&[(l.v340.wrapping_add(1_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v335 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(630);
        }
        630 => {
            return Some(634);
        }
        631 => {
            return Some(if (l.v967 != 0_i64) { 632 } else { 633 });
        }
        632 => {
            let _ = free(&[l.v968]);
            return Some(633);
        }
        633 => {
            return Some(634);
        }
        634 => {
            l.v330 = (l.v330 as i64).wrapping_add(168_i64);
            l.v329 = (l.v329 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v330 != (l.v311 as i64)) { 621 } else { 635 });
        }
        635 => {
            return Some(636);
        }
        636 => {
            l.v965 = ((l.v952 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v990 = (_mm_load_si128(&[l.v959]) as i128);
            l.v991 = ((l.v959.wrapping_add(2_i64)) as i128);
            l.v992 = ((l.v959.wrapping_add(4_i64)) as i128);
            let _ = sub_57c6a0(&[l.v956]);
            return Some(if (l.v924 == -1_i64) { 637 } else { 643 });
        }
        637 => {
            l.v359 = l.v922;
            return Some(if (((((l.v978 as i64).wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 638 } else { 640 });
        }
        638 => {
            let _ = (0_i64, -1_i64);
            l.v360 = 8_i64;
            l.v361 = (((0.0_f64).to_bits() as i64) as f64);
            l.v362 = (0_i64 as u64);
            l.v363 = 0_i64;
            return Some(2126);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part16(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            l.v360 = 8_i64;
            l.v361 = (((0.0_f64).to_bits() as i64) as f64);
            l.v362 = (0_i64 as u64);
            l.v363 = 0_i64;
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v345 = (0_i64 as u64);
            return Some(641);
        }
        641 => {
            let _ = (0_i64, 0_i64);
            return Some(2126);
        }
        642 => {
            return Some(643);
        }
        643 => {
            let _ = ((l.v346 as i64), 120000_i64);
            return Some(if (((l.v931 as i64).wrapping_add(0_i64)) != 0_i64) { 644 } else { 645 });
        }
        644 => {
            l.v346 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(645);
        }
        645 => {
            l.v929 = ((l.v346 as i64) as u64);
            l.v975 = (((0.0_f64).to_bits() as i64) as f64);
            l.v976 = 0_i64;
            let _ = ((l.v977 as i64), ((0.0_f64).to_bits() as i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 646 } else { 647 });
        }
        646 => {
            let _ = (l.v347, __readfsqword(&[4294967272_i64]));
            l.v348 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(648);
        }
        647 => {
            let _ = (l.v347, sub_1846ab0(&[]));
            let _ = __writefsqword(&[4294967280_i64, (l.v348 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(648);
        }
        648 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v347.wrapping_add(1_i64))]);
            let _ = (0_i64, 0_i64);
            l.v935 = (l.v347 as u64);
            let _ = ((l.v936 as i64), (l.v348 as i64));
            l.v921 = ((((((l.v921 as i64) >> 8) << 8) | (((l.v947 as i64) as u8) as i64))) as u128);
            return Some(if ((l.v947 as i64) != 5_i64) { 649 } else { 651 });
        }
        649 => {
            return Some(1210);
        }
        650 => {
            return Some(651);
        }
        651 => {
            l.v349 = (l.v948 as i64);
            return Some(if ((l.v948 as i64) == 0_i64) { 652 } else { 654 });
        }
        652 => {
            return Some(1210);
        }
        653 => {
            return Some(654);
        }
        654 => {
            l.ptr = ((l.v948 as i64).wrapping_add(1_i64));
            return Some(655);
        }
        655 => {
            return Some(if true { 656 } else { 1217 });
        }
        656 => {
            l.v350 = (l.v349.wrapping_add(180_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), l.v349);
            l.v913 = ((l.v349.wrapping_add(313_i64)) as u64);
            l.v351 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v352 = -1_i64;
            return Some(657);
        }
        657 => {
            return Some(if (l.v351 == 0_i64) { 658 } else { 660 });
        }
        658 => {
            l.v352 = (l.v913 as i64);
            return Some(1213);
        }
        659 => {
            return Some(660);
        }
        660 => {
            l.v353 = (l.v350.wrapping_add(12_i64));
            l.v354 = ((l.v350.wrapping_add(2_i64)) as u64);
            l.v355 = (((l.v354 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v354 as i64) >= 5_i64) { 661 } else { 662 });
        }
        661 => {
            l.v354 = (5_i64 as u64);
            return Some(662);
        }
        662 => {
            l.v356 = ((l.v355 as i64).wrapping_neg());
            l.v357 = (memcmp(&[0_i64, (l.v350.wrapping_add(1_i64)), (l.v354 as i64)]) as i32);
            return Some(if ((l.v357 as i64) != 0_i64) { 663 } else { 664 });
        }
        663 => {
            l.v356 = (l.v357 as i64);
            return Some(664);
        }
        664 => {
            l.v358 = (((if (l.v356 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v356 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v352 = (l.v352 as i64).wrapping_add(1_i64) as i64;
            l.v351 = (l.v351 as i64).wrapping_sub(24_i64);
            l.v350 = l.v353;
            return Some(if ((l.v358 as i64) == 1_i64) { 657 } else { 665 });
        }
        665 => {
            return Some(if ((l.v358 as i64) == 0_i64) { 666 } else { 1212 });
        }
        666 => {
            l.v364 = (32_i64.wrapping_mul(l.v352));
            let _ = (0_i64, (l.v917.wrapping_add(0_i64)));
            return Some(if (((l.v917.wrapping_add(0_i64)).wrapping_add(l.v364)) == 4_i64) { 667 } else { 1209 });
        }
        667 => {
            let _ = sub_57c430(&[l.v987, ((l.v917.wrapping_add(0_i64)).wrapping_add((l.v364.wrapping_add(8_i64))))]);
            return Some(668);
        }
        668 => {
            return Some(if (((l.v921 as i64) != 5_i64) || ({ let _ = ({ l.v365 = (l.v948 as i64); (l.v365 as i64) }); ((l.v948 as i64) == 0_i64) })) { 669 } else { 672 });
        }
        669 => {
            return Some(670);
        }
        670 => {
            l.v375 = 0_i64;
            return Some(688);
        }
        671 => {
            return Some(672);
        }
        672 => {
            l.ptr = ((l.v948 as i64).wrapping_add(1_i64));
            return Some(673);
        }
        673 => {
            return Some(if (2_i64 != 0_i64) { 674 } else { 1208 });
        }
        674 => {
            l.v366 = (l.v365.wrapping_add(180_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), l.v365);
            l.v913 = ((l.v365.wrapping_add(313_i64)) as u64);
            l.v367 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v368 = -1_i64;
            return Some(675);
        }
        675 => {
            return Some(if (2_i64 != 0_i64) { 676 } else { 1203 });
        }
        676 => {
            return Some(if (l.v367 != 0_i64) { 677 } else { 1200 });
        }
        677 => {
            l.v369 = (l.v366.wrapping_add(12_i64));
            l.v370 = ((l.v366.wrapping_add(2_i64)) as u64);
            l.v371 = (((l.v370 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v370 as i64) >= 5_i64) { 678 } else { 679 });
        }
        678 => {
            l.v370 = (5_i64 as u64);
            return Some(679);
        }
        679 => {
            l.v372 = ((l.v371 as i64).wrapping_neg());
            l.v373 = (memcmp(&[0_i64, (l.v366.wrapping_add(1_i64)), (l.v370 as i64)]) as i32);
            return Some(if ((l.v373 as i64) != 0_i64) { 680 } else { 681 });
        }
        _ => None,
    }
}

// split-helper 18/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part17(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    match pc {
        680 => {
            l.v372 = (l.v373 as i64);
            return Some(681);
        }
        681 => {
            l.v374 = (((if (l.v372 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v372 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v368 = (l.v368 as i64).wrapping_add(1_i64) as i64;
            l.v367 = (l.v367 as i64).wrapping_sub(24_i64);
            l.v366 = l.v369;
            return Some(if ((l.v374 as i64) == 1_i64) { 682 } else { 684 });
        }
        682 => {
            return Some(675);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(if ((l.v374 as i64) == 0_i64) { 685 } else { 1199 });
        }
        685 => {
            l.v376 = (32_i64.wrapping_mul(l.v368));
            l.v375 = 0_i64;
            return Some(if (((l.v917.wrapping_add(0_i64)).wrapping_add(l.v376)) == 4_i64) { 686 } else { 687 });
        }
        686 => {
            l.v375 = ((l.v917.wrapping_add(0_i64)).wrapping_add((l.v376.wrapping_add(8_i64))));
            return Some(687);
        }
        687 => {
            return Some(688);
        }
        688 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), l.v375);
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), (l.v946.wrapping_add(0_i64)));
            l.ptr = 0_i64;
            let _ = ((l.v917.wrapping_add(0_i64)), 0_i64);
            let _ = (((l.v950 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(689);
        }
        689 => {
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), ((l.v948 as i64).wrapping_add(1_i64)));
            let _ = ((l.n as i64), (l.v948 as i64));
            return Some(690);
        }
        690 => {
            return Some(if true { 691 } else { 1198 });
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(if true { 693 } else { 751 });
        }
        693 => {
            return Some(694);
        }
        694 => {
            l.v48 = l.ptr;
            return Some(if (((l.v917.wrapping_add(0_i64)) == 0_i64) || ((l.v917.wrapping_add(0_i64)) == (l.v913 as i64))) { 695 } else { 744 });
        }
        695 => {
            return Some(if ((((l.v916 as i64).wrapping_add(0_i64)) == 0_i64) || (({ l.v378 = (((l.v916 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)); (l.v378 as i64) }) == 0_i64)) { 696 } else { 743 });
        }
        696 => {
            l.v585 = (l.v976 as f64);
            l.v20 = (l.v977 as i64);
            return Some(if ((l.v977 as i64) < 2_i64) { 697 } else { 699 });
        }
        697 => {
            return Some(1712);
        }
        698 => {
            return Some(699);
        }
        699 => {
            l.v778 = l.v976;
            return Some(if ((l.v977 as i64) >= 21_i64) { 700 } else { 702 });
        }
        700 => {
            return Some(1711);
        }
        701 => {
            return Some(702);
        }
        702 => {
            return Some(if (((l.v977 as i64) & 1_i64) == 0_i64) { 703 } else { 708 });
        }
        703 => {
            l.v48 = l.v976;
            l.v779 = ((l.v976.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v779 as i64) < l.v976) { 704 } else { 706 });
        }
        704 => {
            let _ = ((l.v976.wrapping_add(1_i64)), l.v48);
            return Some(40);
        }
        705 => {
            return Some(706);
        }
        706 => {
            return Some(41);
        }
        707 => {
            return Some(708);
        }
        708 => {
            l.v780 = (l.v976.wrapping_add(8_i64));
            return Some(709);
        }
        709 => {
            l.v585 = (l.v778 as f64);
            return Some(if (l.v20 == 2_i64) { 710 } else { 712 });
        }
        710 => {
            return Some(1712);
        }
        711 => {
            return Some(712);
        }
        712 => {
            l.v48 = (l.v780.wrapping_add(1_i64));
            return Some(713);
        }
        713 => {
            return Some(if true { 714 } else { 742 });
        }
        714 => {
            l.v782 = ((l.v780.wrapping_sub(1_i64)) as u64);
            l.v783 = (l.v780 as u64);
            return Some(if (l.v780 < (l.v782 as i64)) { 715 } else { 726 });
        }
        715 => {
            l.v784 = l.v780;
            return Some(716);
        }
        716 => {
            return Some(if true { 717 } else { 724 });
        }
        717 => {
            l.v785 = (l.v784.wrapping_sub(1_i64));
            let _ = (l.v784, (l.v782 as i64));
            return Some(if ((l.v784.wrapping_sub(1_i64)) == l.v778) { 718 } else { 720 });
        }
        718 => {
            return Some(724);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part18(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    match pc {
        720 => {
            l.v782 = ((l.v784.wrapping_sub(2_i64)) as u64);
            l.v784 = (l.v784 as i64).wrapping_sub(1_i64) as i64;
            return Some(if ((l.v783 as i64) >= (l.v782 as i64)) { 721 } else { 723 });
        }
        721 => {
            return Some(725);
        }
        722 => {
            return Some(723);
        }
        723 => {
            return Some(716);
        }
        724 => {
            l.v785 = l.v778;
            return Some(725);
        }
        725 => {
            let _ = (l.v785, (l.v783 as i64));
            return Some(726);
        }
        726 => {
            l.v49 = (l.v780 as u64);
            let _ = (0_i64, (l.v780.wrapping_add(1_i64)));
            return Some(if (0_i64 < l.v780) { 727 } else { 738 });
        }
        727 => {
            l.v786 = l.v48;
            return Some(728);
        }
        728 => {
            return Some(if true { 729 } else { 736 });
        }
        729 => {
            l.v781 = (l.v786.wrapping_sub(1_i64));
            let _ = (l.v786, (l.v49 as i64));
            return Some(if ((l.v786.wrapping_sub(1_i64)) == l.v778) { 730 } else { 732 });
        }
        730 => {
            return Some(736);
        }
        731 => {
            return Some(732);
        }
        732 => {
            l.v49 = ((l.v786.wrapping_sub(2_i64)) as u64);
            l.v786 = (l.v786 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (0_i64 >= (l.v49 as i64)) { 733 } else { 735 });
        }
        733 => {
            return Some(737);
        }
        734 => {
            return Some(735);
        }
        735 => {
            return Some(728);
        }
        736 => {
            l.v781 = l.v778;
            return Some(737);
        }
        737 => {
            let _ = (l.v781, 0_i64);
            return Some(738);
        }
        738 => {
            l.v780 = (l.v780 as i64).wrapping_add(2_i64);
            l.v48 = (l.v48 as i64).wrapping_add(2_i64);
            l.v585 = (l.v778 as f64);
            return Some(if (l.v780 == (l.v778.wrapping_add(l.v20))) { 739 } else { 741 });
        }
        739 => {
            return Some(1712);
        }
        740 => {
            return Some(741);
        }
        741 => {
            return Some(713);
        }
        742 => {
            return Some(743);
        }
        743 => {
            l.v377 = (((l.v916 as i64).wrapping_add(0_i64)).wrapping_add(8_i64));
            l.v913 = ((l.v377.wrapping_add((32_i64.wrapping_mul(l.v378)))) as u64);
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(745);
        }
        744 => {
            l.v377 = (l.v917.wrapping_add(0_i64));
            return Some(745);
        }
        745 => {
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v377.wrapping_add(32_i64)));
            l.v915 = l.ptr;
            l.ptr = (l.ptr.wrapping_add(1_i64));
            return Some(if (l.v377 == 5_i64) { 746 } else { 750 });
        }
        746 => {
            l.v379 = (l.v377.wrapping_add(1_i64));
            return Some(if (l.v379 != 0_i64) { 747 } else { 749 });
        }
        747 => {
            return Some(751);
        }
        748 => {
            return Some(749);
        }
        749 => {
            return Some(750);
        }
        750 => {
            return Some(692);
        }
        751 => {
            l.v380 = ((l.v377.wrapping_add(2_i64)) as f64);
            let _ = ((l.v920 as i64), (l.v380 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), l.v379);
            return Some(752);
        }
        752 => {
            return Some(if true { 753 } else { 762 });
        }
        753 => {
            l.v381 = (l.v379.wrapping_add(180_i64));
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v379.wrapping_add(313_i64)));
            l.v382 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v918.wrapping_add(0_i64)) as u32) as i64)))));
            l.v383 = -1_i64;
            return Some(754);
        }
        754 => {
            return Some(if (l.v382 != 0_i64) { 755 } else { 757 });
        }
        755 => {
            return Some(762);
        }
        756 => {
            return Some(757);
        }
        757 => {
            l.v383 = (l.v918.wrapping_add(0_i64));
            return Some(758);
        }
        758 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 759 } else { 761 });
        }
        759 => {
            return Some(694);
        }
        _ => None,
    }
}

// split-helper 20/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part19(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            l.v379 = (l.v379.wrapping_add(((4_i64.wrapping_mul(l.v383)).wrapping_add(316_i64))));
            return Some(752);
        }
        762 => {
            l.v384 = (l.v381.wrapping_add(12_i64));
            l.v385 = ((l.v381.wrapping_add(2_i64)) as u64);
            l.v386 = (((l.v385 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v385 as i64) >= 4_i64) { 763 } else { 764 });
        }
        763 => {
            l.v385 = (4_i64 as u64);
            return Some(764);
        }
        764 => {
            l.v387 = ((l.v386 as i64).wrapping_neg());
            l.v388 = (memcmp(&[("meshmiss_".as_ptr() as i64), (l.v381.wrapping_add(1_i64)), (l.v385 as i64)]) as i32);
            return Some(if ((l.v388 as i64) != 0_i64) { 765 } else { 766 });
        }
        765 => {
            l.v387 = (l.v388 as i64);
            return Some(766);
        }
        766 => {
            l.v389 = (((if (l.v387 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v387 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v383 = (l.v383 as i64).wrapping_add(1_i64) as i64;
            l.v382 = (l.v382 as i64).wrapping_sub(24_i64);
            l.v381 = l.v384;
            return Some(if ((l.v389 as i64) == 1_i64) { 767 } else { 769 });
        }
        767 => {
            return Some(754);
        }
        768 => {
            return Some(769);
        }
        769 => {
            return Some(if ((l.v389 as i64) != 0_i64) { 770 } else { 772 });
        }
        770 => {
            return Some(758);
        }
        771 => {
            return Some(772);
        }
        772 => {
            l.v390 = (16_i64.wrapping_mul(l.v383));
            let _ = (((0_i64 as u8) as i64), (if (((((l.v379.wrapping_add(l.v390)) as u8) as i64) != 2_i64) || ((l.v379.wrapping_add((l.v390.wrapping_add(4_i64)))) != 0_i64)) { 1_i64 } else { 0_i64 }));
            return Some(if ((0_i64 | (if (((l.n as i64) == 0_i64) || ((l.v921 as i64) != 5_i64)) { 1_i64 } else { 0_i64 })) != 0_i64) { 773 } else { 775 });
        }
        773 => {
            return Some(694);
        }
        774 => {
            return Some(775);
        }
        775 => {
            let _ = ((l.v923 as i64), (l.v379.wrapping_add((l.v390.wrapping_add(8_i64)))));
            l.v391 = (((l.v939 as i64).wrapping_add(0_i64)) as f64);
            l.v392 = ((l.n as i64) as u64);
            return Some(776);
        }
        776 => {
            return Some(if (2_i64 != 0_i64) { 777 } else { 787 });
        }
        777 => {
            l.v393 = (((l.v392 as i64).wrapping_add(360_i64)) as u64);
            let _ = ((l.v918.wrapping_add(0_i64)), ((l.v392 as i64).wrapping_add(626_i64)));
            l.v394 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v918.wrapping_add(0_i64)) as u32) as i64)))));
            l.v395 = -1_i64;
            return Some(778);
        }
        778 => {
            return Some(if (l.v394 == 0_i64) { 779 } else { 785 });
        }
        779 => {
            l.v395 = (l.v918.wrapping_add(0_i64));
            return Some(780);
        }
        780 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 781 } else { 783 });
        }
        781 => {
            return Some(694);
        }
        782 => {
            return Some(783);
        }
        783 => {
            l.v392 = (((l.v392 as i64).wrapping_add(((8_i64.wrapping_mul(l.v395)).wrapping_add(632_i64)))) as u64);
            return Some(776);
        }
        784 => {
            return Some(785);
        }
        785 => {
            return Some(787);
        }
        786 => {
            return Some(776);
        }
        787 => {
            l.v396 = (((l.v393 as i64).wrapping_add(24_i64)) as u64);
            l.v397 = (((l.v393 as i64).wrapping_add(16_i64)) as u64);
            l.v398 = (((l.v397 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v397 as i64) >= 6_i64) { 788 } else { 789 });
        }
        788 => {
            l.v397 = (6_i64 as u64);
            return Some(789);
        }
        789 => {
            l.v399 = ((l.v398 as i64).wrapping_neg());
            l.v400 = (memcmp(&[0_i64, ((l.v393 as i64).wrapping_add(8_i64)), (l.v397 as i64)]) as i32);
            return Some(if ((l.v400 as i64) != 0_i64) { 790 } else { 791 });
        }
        790 => {
            l.v399 = (l.v400 as i64);
            return Some(791);
        }
        791 => {
            l.v401 = (((if (l.v399 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v399 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v395 = (l.v395 as i64).wrapping_add(1_i64) as i64;
            l.v394 = (l.v394 as i64).wrapping_sub(24_i64);
            l.v393 = ((l.v396 as i64) as u64);
            return Some(if ((l.v401 as i64) == 1_i64) { 792 } else { 794 });
        }
        792 => {
            return Some(778);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(if ((l.v401 as i64) != 0_i64) { 795 } else { 797 });
        }
        795 => {
            return Some(780);
        }
        796 => {
            return Some(797);
        }
        797 => {
            l.v402 = (32_i64.wrapping_mul(l.v395));
            l.v403 = (l.src.wrapping_add(0_i64));
            return Some(if (((l.v392 as i64).wrapping_add(l.v402)) == 4_i64) { 798 } else { 1197 });
        }
        798 => {
            l.v404 = ((l.v402.wrapping_add((l.v392 as i64))) as u64);
            return Some(if ((l.v923 as i64) < ((l.v404 as i64).wrapping_add(24_i64))) { 799 } else { 1196 });
        }
        799 => {
            let _ = ((l.v923 as i64), (((l.v404 as i64).wrapping_add(16_i64)).wrapping_add((32_i64.wrapping_mul((l.v923 as i64))))));
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part20(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            return Some(if true { 801 } else { 1195 });
        }
        801 => {
            l.v405 = (l.v403.wrapping_add(360_i64));
            l.v406 = l.v403;
            l.v407 = (l.v403.wrapping_add(313_i64));
            l.v408 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v407))));
            l.v409 = -1_i64;
            return Some(802);
        }
        802 => {
            return Some(if (l.v408 == 0_i64) { 803 } else { 805 });
        }
        803 => {
            l.v409 = l.v407;
            return Some(1191);
        }
        804 => {
            return Some(805);
        }
        805 => {
            l.v410 = (l.v405.wrapping_add(24_i64));
            l.v411 = ((l.v405.wrapping_add(2_i64)) as u64);
            l.v412 = (((l.v411 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v411 as i64) >= 4_i64) { 806 } else { 807 });
        }
        806 => {
            l.v411 = (4_i64 as u64);
            return Some(807);
        }
        807 => {
            l.v413 = ((l.v412 as i64).wrapping_neg());
            l.v414 = (memcmp(&[0_i64, (l.v405.wrapping_add(1_i64)), (l.v411 as i64)]) as i32);
            return Some(if ((l.v414 as i64) != 0_i64) { 808 } else { 809 });
        }
        808 => {
            l.v413 = (l.v414 as i64);
            return Some(809);
        }
        809 => {
            l.v415 = (((if (l.v413 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v413 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v409 = (l.v409 as i64).wrapping_add(1_i64) as i64;
            l.v408 = (l.v408 as i64).wrapping_sub(24_i64);
            l.v405 = l.v410;
            return Some(if ((l.v415 as i64) == 1_i64) { 802 } else { 810 });
        }
        810 => {
            return Some(if ((l.v415 as i64) == 0_i64) { 811 } else { 1190 });
        }
        811 => {
            l.v416 = (32_i64.wrapping_mul(l.v409));
            return Some(if (((l.v406.wrapping_add(l.v416)) != 2_i64) || (((l.v406.wrapping_add((l.v416.wrapping_add(8_i64)))) != 0_i64) || ({ let _ = ({ l.v417 = ((l.v406.wrapping_add((l.v416.wrapping_add(16_i64)))) as u64); (l.v417 as i64) }); ({ let _ = ({ let _ = 0_i64; l.v988 }); (((l.v417 as i64) >= (l.v989 as i64)) || (l.v988 == 0_i64)) }) }))) { 812 } else { 815 });
        }
        812 => {
            return Some(813);
        }
        813 => {
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(817);
        }
        814 => {
            return Some(815);
        }
        815 => {
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), ((32_i64.wrapping_mul((l.v417 as i64))).wrapping_add(l.v988)));
            l.v432 = sub_177ccd0(&[0_i64, 19_i64]);
            return Some(if ((l.v432 == 0_i64) || ((l.v432 != 2_i64) || ((l.v432.wrapping_add(8_i64)) != 0_i64))) { 816 } else { 823 });
        }
        816 => {
            return Some(817);
        }
        817 => {
            l.v418 = ((l.v923 as i64) as f64);
            l.v956 = -1_i64;
            return Some(if ((l.v923 as i64) == 5_i64) { 818 } else { 820 });
        }
        818 => {
            return Some(827);
        }
        819 => {
            return Some(820);
        }
        820 => {
            return Some(821);
        }
        821 => {
            l.v431 = 0_i64;
            return Some(855);
        }
        822 => {
            return Some(823);
        }
        823 => {
            let _ = sub_57c730(&[l.v956, (l.v947 as i64), ((l.v938 as i64).wrapping_add(0_i64)), l.v928, (l.v432.wrapping_add(16_i64))]);
            l.v418 = ((l.v923 as i64) as f64);
            return Some(if ((l.v923 as i64) != 5_i64) { 824 } else { 826 });
        }
        824 => {
            return Some(821);
        }
        825 => {
            return Some(826);
        }
        826 => {
            return Some(827);
        }
        827 => {
            l.v419 = ((l.v418 as i64).wrapping_add(8_i64));
            return Some(if (l.v419 == 0_i64) { 828 } else { 830 });
        }
        828 => {
            return Some(821);
        }
        829 => {
            return Some(830);
        }
        830 => {
            l.v420 = ((l.v923 as i64).wrapping_add(16_i64));
            return Some(831);
        }
        831 => {
            return Some(if (2_i64 != 0_i64) { 832 } else { 842 });
        }
        832 => {
            l.v421 = (l.v419.wrapping_add(360_i64));
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v419.wrapping_add(626_i64)));
            l.v422 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v918.wrapping_add(0_i64)) as u32) as i64)))));
            l.v423 = -1_i64;
            return Some(833);
        }
        833 => {
            return Some(if (l.v422 == 0_i64) { 834 } else { 840 });
        }
        834 => {
            l.v423 = (l.v918.wrapping_add(0_i64));
            return Some(835);
        }
        835 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 836 } else { 838 });
        }
        836 => {
            return Some(821);
        }
        837 => {
            return Some(838);
        }
        838 => {
            l.v419 = (l.v419.wrapping_add(((8_i64.wrapping_mul(l.v423)).wrapping_add(632_i64))));
            return Some(831);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part21(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            return Some(842);
        }
        841 => {
            return Some(831);
        }
        842 => {
            l.v424 = (l.v421.wrapping_add(24_i64));
            l.v425 = ((l.v421.wrapping_add(16_i64)) as u64);
            l.v426 = (((l.v425 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v425 as i64) >= 10_i64) { 843 } else { 844 });
        }
        843 => {
            l.v425 = (10_i64 as u64);
            return Some(844);
        }
        844 => {
            l.v427 = ((l.v426 as i64).wrapping_neg());
            l.v428 = (memcmp(&[0_i64, (l.v421.wrapping_add(8_i64)), (l.v425 as i64)]) as i32);
            return Some(if ((l.v428 as i64) != 0_i64) { 845 } else { 846 });
        }
        845 => {
            l.v427 = (l.v428 as i64);
            return Some(846);
        }
        846 => {
            l.v429 = (((if (l.v427 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v427 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v423 = (l.v423 as i64).wrapping_add(1_i64) as i64;
            l.v422 = (l.v422 as i64).wrapping_sub(24_i64);
            l.v421 = l.v424;
            return Some(if ((l.v429 as i64) == 1_i64) { 847 } else { 849 });
        }
        847 => {
            return Some(833);
        }
        848 => {
            return Some(849);
        }
        849 => {
            return Some(if ((l.v429 as i64) != 0_i64) { 850 } else { 852 });
        }
        850 => {
            return Some(835);
        }
        851 => {
            return Some(852);
        }
        852 => {
            l.v430 = (32_i64.wrapping_mul(l.v423));
            l.v431 = (l.v419.wrapping_add((l.v430.wrapping_add(8_i64))));
            return Some(if ((l.v419.wrapping_add(l.v430)) != 4_i64) { 853 } else { 854 });
        }
        853 => {
            l.v431 = 0_i64;
            return Some(854);
        }
        854 => {
            return Some(855);
        }
        855 => {
            let _ = ((l.v921 as i64), l.v431);
            let _ = ((l.v918.wrapping_add(0_i64)), 0_i64);
            return Some(856);
        }
        856 => {
            return Some(857);
        }
        857 => {
            return Some(if (2_i64 != 0_i64) { 858 } else { 1186 });
        }
        858 => {
            l.v433 = (l.dest.wrapping_add(0_i64));
            return Some(if (((l.v918.wrapping_add(0_i64)) != 0_i64) && ((l.v918.wrapping_add(0_i64)) != (l.dest.wrapping_add(0_i64)))) { 859 } else { 861 });
        }
        859 => {
            l.v434 = (l.v918.wrapping_add(0_i64));
            return Some(864);
        }
        860 => {
            return Some(861);
        }
        861 => {
            return Some(if ((l.v921 as i64) != 0_i64) { 862 } else { 1184 });
        }
        862 => {
            l.v434 = ((l.v921 as i64).wrapping_add(8_i64));
            l.v435 = ((l.v921 as i64).wrapping_add(16_i64));
            l.v433 = (l.v434.wrapping_add((4_i64.wrapping_mul(l.v435))));
            return Some(if (l.v435 != 0_i64) { 863 } else { 1183 });
        }
        863 => {
            let _ = ((l.dest.wrapping_add(0_i64)), (l.v434.wrapping_add((4_i64.wrapping_mul(l.v435)))));
            let _ = ((l.v921 as i64), 0_i64);
            return Some(864);
        }
        864 => {
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v434.wrapping_add(4_i64)));
            return Some(if (l.v434 != 5_i64) { 865 } else { 867 });
        }
        865 => {
            return Some(857);
        }
        866 => {
            return Some(867);
        }
        867 => {
            l.v436 = ((l.v434.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v436 as i64) == 0_i64) { 868 } else { 870 });
        }
        868 => {
            return Some(857);
        }
        869 => {
            return Some(870);
        }
        870 => {
            let _ = ((l.v920 as i64), l.v434);
            l.v437 = (l.v434.wrapping_add(2_i64));
            let _ = ((l.n as i64), (l.v436 as i64));
            return Some(871);
        }
        871 => {
            return Some(if true { 872 } else { 1182 });
        }
        872 => {
            l.v438 = (((l.v436 as i64).wrapping_add(360_i64)) as u64);
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v436 as i64).wrapping_add(626_i64)));
            l.v439 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.src.wrapping_add(0_i64)) as u32) as i64)))));
            l.v440 = -1_i64;
            return Some(873);
        }
        873 => {
            return Some(if (l.v439 == 0_i64) { 874 } else { 876 });
        }
        874 => {
            l.v440 = (l.src.wrapping_add(0_i64));
            return Some(1178);
        }
        875 => {
            return Some(876);
        }
        876 => {
            l.v441 = (((l.v438 as i64).wrapping_add(24_i64)) as u64);
            l.v442 = (((l.v438 as i64).wrapping_add(16_i64)) as u64);
            l.v443 = (((l.v442 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v442 as i64) >= 4_i64) { 877 } else { 878 });
        }
        877 => {
            l.v442 = (4_i64 as u64);
            return Some(878);
        }
        878 => {
            l.v444 = ((l.v443 as i64).wrapping_neg());
            l.v445 = (memcmp(&[0_i64, ((l.v438 as i64).wrapping_add(8_i64)), (l.v442 as i64)]) as i32);
            return Some(if ((l.v445 as i64) != 0_i64) { 879 } else { 880 });
        }
        879 => {
            l.v444 = (l.v445 as i64);
            return Some(880);
        }
        _ => None,
    }
}

// split-helper 23/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part22(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            l.v446 = (((if (l.v444 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v444 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v440 = (l.v440 as i64).wrapping_add(1_i64) as i64;
            l.v439 = (l.v439 as i64).wrapping_sub(24_i64);
            l.v438 = ((l.v441 as i64) as u64);
            return Some(if ((l.v446 as i64) == 1_i64) { 873 } else { 881 });
        }
        881 => {
            return Some(if ((l.v446 as i64) == 0_i64) { 882 } else { 1177 });
        }
        882 => {
            l.v447 = (32_i64.wrapping_mul(l.v440));
            return Some(if (((l.v436 as i64).wrapping_add(l.v447)) != 0_i64) { 883 } else { 890 });
        }
        883 => {
            return Some(if (((l.v436 as i64).wrapping_add(l.v447)) != 2_i64) { 884 } else { 886 });
        }
        884 => {
            return Some(856);
        }
        885 => {
            return Some(886);
        }
        886 => {
            l.v448 = ((l.v447.wrapping_add((l.v436 as i64))) as u64);
            return Some(if ((((l.v448 as i64).wrapping_add(8_i64)) != 0_i64) || (((l.v448 as i64).wrapping_add(16_i64)) != 4_i64)) { 887 } else { 889 });
        }
        887 => {
            return Some(856);
        }
        888 => {
            return Some(889);
        }
        889 => {
            return Some(890);
        }
        890 => {
            return Some(891);
        }
        891 => {
            l.v449 = ((l.v920 as i64).wrapping_add(16_i64));
            l.v450 = ((l.n as i64) as u64);
            return Some(892);
        }
        892 => {
            return Some(if (2_i64 != 0_i64) { 893 } else { 903 });
        }
        893 => {
            l.v451 = (((l.v450 as i64).wrapping_add(360_i64)) as u64);
            let _ = ((l.n as i64), (l.v450 as i64));
            l.v452 = ((l.v450 as i64).wrapping_add(626_i64));
            l.v453 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v452))));
            l.v454 = -1_i64;
            return Some(894);
        }
        894 => {
            return Some(if (l.v453 == 0_i64) { 895 } else { 901 });
        }
        895 => {
            l.v454 = l.v452;
            return Some(896);
        }
        896 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 897 } else { 899 });
        }
        897 => {
            return Some(856);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.v450 = (((l.n as i64).wrapping_add(((8_i64.wrapping_mul(l.v454)).wrapping_add(632_i64)))) as u64);
            return Some(892);
        }
        900 => {
            return Some(901);
        }
        901 => {
            return Some(903);
        }
        902 => {
            return Some(892);
        }
        903 => {
            l.v455 = (((l.v451 as i64).wrapping_add(24_i64)) as u64);
            l.v456 = (((l.v451 as i64).wrapping_add(16_i64)) as u64);
            l.v457 = (((l.v456 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v456 as i64) >= 10_i64) { 904 } else { 905 });
        }
        904 => {
            l.v456 = (10_i64 as u64);
            return Some(905);
        }
        905 => {
            l.v458 = ((l.v457 as i64).wrapping_neg());
            l.v459 = (memcmp(&[0_i64, ((l.v451 as i64).wrapping_add(8_i64)), (l.v456 as i64)]) as i32);
            return Some(if ((l.v459 as i64) != 0_i64) { 906 } else { 907 });
        }
        906 => {
            l.v458 = (l.v459 as i64);
            return Some(907);
        }
        907 => {
            l.v460 = (((if (l.v458 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v458 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v454 = (l.v454 as i64).wrapping_add(1_i64) as i64;
            l.v453 = (l.v453 as i64).wrapping_sub(24_i64);
            l.v451 = ((l.v455 as i64) as u64);
            return Some(if ((l.v460 as i64) == 1_i64) { 908 } else { 910 });
        }
        908 => {
            return Some(894);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(if ((l.v460 as i64) != 0_i64) { 911 } else { 913 });
        }
        911 => {
            return Some(896);
        }
        912 => {
            return Some(913);
        }
        913 => {
            l.v461 = (32_i64.wrapping_mul(l.v454));
            return Some(if (((l.n as i64).wrapping_add(l.v461)) == 5_i64) { 914 } else { 1175 });
        }
        914 => {
            let _ = ((l.n as i64), (l.v461.wrapping_add((l.n as i64))));
            l.v462 = ((l.n as i64).wrapping_add(8_i64));
            return Some(if (l.v462 != 0_i64) { 915 } else { 1174 });
        }
        915 => {
            l.v463 = ((l.n as i64).wrapping_add(16_i64));
            return Some(916);
        }
        916 => {
            return Some(if true { 917 } else { 1173 });
        }
        917 => {
            l.v464 = (l.v462.wrapping_add(360_i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v462.wrapping_add(626_i64)));
            l.v465 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.src.wrapping_add(0_i64)) as u32) as i64)))));
            l.v466 = -1_i64;
            return Some(918);
        }
        918 => {
            return Some(if (l.v465 == 0_i64) { 919 } else { 921 });
        }
        919 => {
            l.v466 = (l.src.wrapping_add(0_i64));
            return Some(1169);
        }
        _ => None,
    }
}

// split-helper 24/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part23(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            return Some(921);
        }
        921 => {
            l.v467 = (l.v464.wrapping_add(24_i64));
            l.v468 = ((l.v464.wrapping_add(16_i64)) as u64);
            l.v469 = (((l.v468 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v468 as i64) >= 8_i64) { 922 } else { 923 });
        }
        922 => {
            l.v468 = (8_i64 as u64);
            return Some(923);
        }
        923 => {
            l.v470 = ((l.v469 as i64).wrapping_neg());
            l.v471 = (memcmp(&[0_i64, (l.v464.wrapping_add(8_i64)), (l.v468 as i64)]) as i32);
            return Some(if ((l.v471 as i64) != 0_i64) { 924 } else { 925 });
        }
        924 => {
            l.v470 = (l.v471 as i64);
            return Some(925);
        }
        925 => {
            l.v472 = (((if (l.v470 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v470 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v466 = (l.v466 as i64).wrapping_add(1_i64) as i64;
            l.v465 = (l.v465 as i64).wrapping_sub(24_i64);
            l.v464 = l.v467;
            return Some(if ((l.v472 as i64) == 1_i64) { 918 } else { 926 });
        }
        926 => {
            return Some(if ((l.v472 as i64) == 0_i64) { 927 } else { 1168 });
        }
        927 => {
            l.v473 = (32_i64.wrapping_mul(l.v466));
            return Some(if ((l.v462.wrapping_add(l.v473)) != 2_i64) { 928 } else { 930 });
        }
        928 => {
            return Some(856);
        }
        929 => {
            return Some(930);
        }
        930 => {
            return Some(if ((l.v462.wrapping_add((l.v473.wrapping_add(8_i64)))) != 0_i64) { 931 } else { 933 });
        }
        931 => {
            return Some(856);
        }
        932 => {
            return Some(933);
        }
        933 => {
            let _ = sub_57c730(&[l.v959, (l.v947 as i64), ((l.v938 as i64).wrapping_add(0_i64)), l.v928, (l.v473.wrapping_add((l.v462.wrapping_add(16_i64))))]);
            l.v993 = (l.v959.wrapping_add(0_i64));
            return Some(if ((l.v959.wrapping_add(0_i64)) == -1_i64) { 934 } else { 936 });
        }
        934 => {
            return Some(856);
        }
        935 => {
            return Some(936);
        }
        936 => {
            l.v980 = (l.v959.wrapping_add(1_i64));
            l.v979 = ((l.v959.wrapping_add(2_i64)) as u64);
            l.v474 = sub_177ccd0(&[0_i64, 7_i64]);
            let _ = sub_57d140(&[l.v953, (l.v947 as i64), ((l.v938 as i64).wrapping_add(0_i64)), l.v928, l.v474]);
            l.v475 = sub_177ccd0(&[0_i64, 8_i64]);
            return Some(if ((l.v475 != 0_i64) && ((((l.v939 as i64).wrapping_add(0_i64)) != 0_i64) && ((l.v475 == 2_i64) && ((l.v475.wrapping_add(8_i64)) == 0_i64)))) { 937 } else { 938 });
        }
        937 => {
            let _ = sub_57c730(&[l.v967, (l.v947 as i64), ((l.v938 as i64).wrapping_add(0_i64)), l.v928, (l.v475.wrapping_add(16_i64))]);
            return Some(939);
        }
        938 => {
            l.v967 = -1_i64;
            return Some(939);
        }
        939 => {
            l.v476 = sub_177ccd0(&[0_i64, 9_i64]);
            return Some(if ((l.v476 != 0_i64) && ((((l.v939 as i64).wrapping_add(0_i64)) != 0_i64) && ((l.v476 == 2_i64) && ((l.v476.wrapping_add(8_i64)) == 0_i64)))) { 940 } else { 941 });
        }
        940 => {
            let _ = sub_57c730(&[0_i64, (l.v947 as i64), ((l.v938 as i64).wrapping_add(0_i64)), l.v928, (l.v476.wrapping_add(16_i64))]);
            return Some(942);
        }
        941 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(942);
        }
        942 => {
            l.v981 = l.v953;
            return Some(if (l.v953 == -1_i64) { 943 } else { 944 });
        }
        943 => {
            l.v972 = (({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v979 as i64).wrapping_div(_d) } }) as u64);
            return Some(945);
        }
        944 => {
            l.v972 = ((l.v955 as i64) as u64);
            return Some(945);
        }
        945 => {
            return Some(if (((l.v972 as i64) < 3_i64) || (((l.v950 as i64).wrapping_add(0_i64)) >= (l.v929 as i64))) { 946 } else { 957 });
        }
        946 => {
            return Some(947);
        }
        947 => {
            return Some(if ((0_i64.wrapping_add(0_i64)) > 0_i64) { 948 } else { 949 });
        }
        948 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(949);
        }
        949 => {
            return Some(if (l.v967 > 0_i64) { 950 } else { 951 });
        }
        950 => {
            let _ = free(&[l.v968]);
            return Some(951);
        }
        951 => {
            return Some(if (l.v953 > 0_i64) { 952 } else { 953 });
        }
        952 => {
            let _ = free(&[l.v954]);
            return Some(953);
        }
        953 => {
            return Some(if (l.v993 != 0_i64) { 954 } else { 955 });
        }
        954 => {
            let _ = free(&[l.v980]);
            return Some(955);
        }
        955 => {
            return Some(856);
        }
        956 => {
            return Some(957);
        }
        957 => {
            l.v941 = (0_i64 as u64);
            return Some(958);
        }
        958 => {
            return Some(if (2_i64 != 0_i64) { 959 } else { 1167 });
        }
        959 => {
            l.v478 = ((l.v941 as i64) as u64);
            return Some(if (l.v981 != -1_i64) { 960 } else { 963 });
        }
        _ => None,
    }
}

// split-helper 25/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part24(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    match pc {
        960 => {
            return Some(if ((l.v941 as i64) >= (l.v955 as i64)) { 961 } else { 962 });
        }
        961 => {
            let _ = sub_172658(&[(l.v941 as i64), (l.v955 as i64), 0_i64]);
            return Some(962);
        }
        962 => {
            l.v478 = ((l.v954.wrapping_add((l.v941 as i64))) as u64);
            return Some(963);
        }
        963 => {
            l.v479 = (l.v915 as u64);
            l.v920 = ((((((l.v920 as i64) >> 8) << 8) | (((if ((l.v967 != -1_i64) && (((0_i64.wrapping_add(0_i64)) != -1_i64) && ((((l.v939 as i64).wrapping_add(0_i64)) != 0_i64) && (l.v956 != -1_i64)))) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(if ((l.v920 as i64) == 1_i64) { 964 } else { 1050 });
        }
        964 => {
            l.v480 = (0_i64.wrapping_add(2_i64));
            l.v481 = (((4_i64.wrapping_mul((l.v478 as i64))).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v481 as i64) >= (0_i64.wrapping_add(2_i64))) { 965 } else { 967 });
        }
        965 => {
            return Some(977);
        }
        966 => {
            return Some(967);
        }
        967 => {
            l.v482 = (4_i64.wrapping_mul((l.v478 as i64)));
            l.v483 = 0_i64;
            return Some(if ((l.v482.wrapping_add(2_i64)) >= (0_i64.wrapping_add(2_i64))) { 968 } else { 970 });
        }
        968 => {
            return Some(977);
        }
        969 => {
            return Some(970);
        }
        970 => {
            l.v483 = (((((l.v483 as i64) >> 8) << 8) | (((if (((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v481 as i64))))) > ((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v482))))) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            l.v484 = (l.v482.wrapping_add(l.v483));
            return Some(if ((l.v482.wrapping_add(l.v483)) >= (0_i64.wrapping_add(2_i64))) { 971 } else { 973 });
        }
        971 => {
            return Some(1539);
        }
        972 => {
            return Some(973);
        }
        973 => {
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul((l.v482.wrapping_add(2_i64)))))) > ((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v484))))) { 974 } else { 975 });
        }
        974 => {
            l.v483 = 2_i64;
            return Some(975);
        }
        975 => {
            let _ = (0_i64, (l.v482.wrapping_add(3_i64)));
            return Some(if ((l.v482.wrapping_add(3_i64)) >= (0_i64.wrapping_add(2_i64))) { 976 } else { 980 });
        }
        976 => {
            return Some(977);
        }
        977 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) > (l.v481 as i64)) { 978 } else { 979 });
        }
        978 => {
            l.v481 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(979);
        }
        979 => {
            let _ = sub_172658(&[(l.v481 as i64), (0_i64.wrapping_add(2_i64)), 0_i64]);
            return Some(980);
        }
        980 => {
            l.v484 = (l.v483.wrapping_add(l.v482));
            return Some(if ((l.v483.wrapping_add(l.v482)) >= (0_i64.wrapping_add(2_i64))) { 981 } else { 983 });
        }
        981 => {
            return Some(1539);
        }
        982 => {
            return Some(983);
        }
        983 => {
            return Some(if (((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(0_i64)))) > ((0_i64.wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v484))))) { 984 } else { 985 });
        }
        984 => {
            l.v483 = 3_i64;
            return Some(985);
        }
        985 => {
            l.v485 = ((l.v482 | l.v483) as u64);
            return Some(if ((l.v485 as i64) >= (l.v969 as i64)) { 986 } else { 987 });
        }
        986 => {
            let _ = sub_172658(&[(l.v485 as i64), (l.v969 as i64), 0_i64]);
            return Some(987);
        }
        987 => {
            l.v486 = ((l.v968.wrapping_add((l.v485 as i64))) as f64);
            l.v487 = ((l.v486 as i64) as u64);
            return Some(if ((l.v486 as i64) < ((0.0_f64).to_bits() as i64)) { 988 } else { 989 });
        }
        988 => {
            l.v487 = (0_i64 as u64);
            return Some(989);
        }
        989 => {
            return Some(if ((l.v486 as i64) > ((1.844674407370955e19_f64).to_bits() as i64)) { 990 } else { 991 });
        }
        990 => {
            l.v487 = (-1_i64 as u64);
            return Some(991);
        }
        991 => {
            l.v479 = (0_i64 as u64);
            return Some(if (((l.v939 as i64).wrapping_add(0_i64)) == 5_i64) { 992 } else { 1025 });
        }
        992 => {
            l.v488 = (((l.v939 as i64).wrapping_add(0_i64)).wrapping_add(8_i64));
            return Some(if (l.v488 == 0_i64) { 993 } else { 995 });
        }
        993 => {
            return Some(1017);
        }
        994 => {
            return Some(995);
        }
        995 => {
            let _ = ((l.src.wrapping_add(0_i64)), (((l.v939 as i64).wrapping_add(0_i64)).wrapping_add(16_i64)));
            return Some(996);
        }
        996 => {
            return Some(if true { 997 } else { 1024 });
        }
        997 => {
            l.v489 = (l.v488.wrapping_add(360_i64));
            let _ = ((l.n as i64), (l.v488.wrapping_add(626_i64)));
            l.v490 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.n as i64)))));
            l.v491 = (-1_i64 as u64);
            return Some(998);
        }
        998 => {
            return Some(if (l.v490 == 0_i64) { 999 } else { 1001 });
        }
        999 => {
            l.v491 = ((l.n as i64) as u64);
            return Some(1020);
        }
        _ => None,
    }
}

// split-helper 26/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part25(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1000 => {
            return Some(1001);
        }
        1001 => {
            l.v492 = (l.v489.wrapping_add(24_i64));
            l.v493 = ((l.v489.wrapping_add(16_i64)) as u64);
            l.v494 = (((l.v493 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v493 as i64) >= 6_i64) { 1002 } else { 1003 });
        }
        1002 => {
            l.v493 = (6_i64 as u64);
            return Some(1003);
        }
        1003 => {
            l.v495 = ((l.v494 as i64).wrapping_neg());
            l.v496 = (memcmp(&[0_i64, (l.v489.wrapping_add(8_i64)), (l.v493 as i64)]) as i32);
            return Some(if ((l.v496 as i64) != 0_i64) { 1004 } else { 1005 });
        }
        1004 => {
            l.v495 = (l.v496 as i64);
            return Some(1005);
        }
        1005 => {
            l.v497 = (((if (l.v495 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v495 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v491 = (l.v491 as i64).wrapping_add(1_i64) as u64;
            l.v490 = (l.v490 as i64).wrapping_sub(24_i64);
            l.v489 = l.v492;
            return Some(if ((l.v497 as i64) == 1_i64) { 998 } else { 1006 });
        }
        1006 => {
            return Some(if ((l.v497 as i64) == 0_i64) { 1007 } else { 1019 });
        }
        1007 => {
            l.v498 = (32_i64.wrapping_mul((l.v491 as i64)));
            return Some(if ((l.v488.wrapping_add(l.v498)) == 4_i64) { 1008 } else { 1016 });
        }
        1008 => {
            l.v479 = (0_i64 as u64);
            return Some(if ((l.v487 as i64) < (l.v488.wrapping_add((l.v498.wrapping_add(24_i64))))) { 1009 } else { 1014 });
        }
        1009 => {
            l.v499 = (l.v498.wrapping_add((l.v488.wrapping_add(16_i64))));
            l.v479 = (0_i64 as u64);
            return Some(if ((l.v499.wrapping_add(((32_i64.wrapping_mul((l.v487 as i64))).wrapping_add(8_i64)))) == 0_i64) { 1010 } else { 1011 });
        }
        1010 => {
            l.v479 = ((l.v499.wrapping_add(((32_i64.wrapping_mul((l.v487 as i64))).wrapping_add(16_i64)))) as u64);
            return Some(1011);
        }
        1011 => {
            return Some(if ((l.v499.wrapping_add((32_i64.wrapping_mul((l.v487 as i64))))) != 2_i64) { 1012 } else { 1013 });
        }
        1012 => {
            l.v479 = (0_i64 as u64);
            return Some(1013);
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            return Some(1024);
        }
        1015 => {
            return Some(1016);
        }
        1016 => {
            return Some(1017);
        }
        1017 => {
            l.v479 = (0_i64 as u64);
            return Some(1024);
        }
        1018 => {
            return Some(1019);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1021 } else { 1023 });
        }
        1021 => {
            return Some(1017);
        }
        1022 => {
            return Some(1023);
        }
        1023 => {
            l.v488 = (l.v488.wrapping_add(((8_i64.wrapping_mul((l.v491 as i64))).wrapping_add(632_i64))));
            return Some(996);
        }
        1024 => {
            return Some(1025);
        }
        1025 => {
            l.v500 = ((16_i64.wrapping_mul((l.v487 as i64))) as u64);
            let _ = (((l.v963 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = (((l.v970 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            return Some(if ((l.v500 as i64) < (l.v958 as i64)) { 1026 } else { 1027 });
        }
        1026 => {
            let _ = (((l.v970 as i64).wrapping_add(0_i64)), (l.v957.wrapping_add((l.v500 as i64))));
            return Some(1027);
        }
        1027 => {
            return Some(if (((l.v500 as i64).wrapping_add(1_i64)) < (l.v958 as i64)) { 1028 } else { 1029 });
        }
        1028 => {
            let _ = (((l.v963 as i64).wrapping_add(0_i64)), (l.v957.wrapping_add(((l.v500 as i64).wrapping_add(1_i64)))));
            return Some(1029);
        }
        1029 => {
            l.v927 = (((0.0_f64).to_bits() as i64) as f64);
            l.v925 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v500 as i64).wrapping_add(2_i64)) < (l.v958 as i64)) { 1030 } else { 1031 });
        }
        1030 => {
            l.v925 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(2_i64)))) as f64);
            return Some(1031);
        }
        1031 => {
            return Some(if (((l.v500 as i64).wrapping_add(4_i64)) < (l.v958 as i64)) { 1032 } else { 1033 });
        }
        1032 => {
            l.v927 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(4_i64)))) as f64);
            return Some(1033);
        }
        1033 => {
            l.v933 = (((0.0_f64).to_bits() as i64) as f64);
            l.v932 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v500 as i64).wrapping_add(5_i64)) < (l.v958 as i64)) { 1034 } else { 1035 });
        }
        1034 => {
            l.v932 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(5_i64)))) as f64);
            return Some(1035);
        }
        1035 => {
            return Some(if (((l.v500 as i64).wrapping_add(6_i64)) < (l.v958 as i64)) { 1036 } else { 1037 });
        }
        1036 => {
            l.v933 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(6_i64)))) as f64);
            return Some(1037);
        }
        1037 => {
            let _ = (((l.v971 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            l.v943 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v500 as i64).wrapping_add(8_i64)) < (l.v958 as i64)) { 1038 } else { 1039 });
        }
        1038 => {
            l.v943 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(8_i64)))) as f64);
            return Some(1039);
        }
        1039 => {
            return Some(if (((l.v500 as i64).wrapping_add(9_i64)) < (l.v958 as i64)) { 1040 } else { 1041 });
        }
        _ => None,
    }
}

// split-helper 27/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part26(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1813c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            let _ = (((l.v971 as i64).wrapping_add(0_i64)), (l.v957.wrapping_add(((l.v500 as i64).wrapping_add(9_i64)))));
            return Some(1041);
        }
        1041 => {
            let _ = ((l.v940 as i64), ((0.0_f64).to_bits() as i64));
            let _ = (l.v942, ((0.0_f64).to_bits() as i64));
            return Some(if (((l.v500 as i64).wrapping_add(10_i64)) < (l.v958 as i64)) { 1042 } else { 1043 });
        }
        1042 => {
            l.v942 = (l.v957.wrapping_add(((l.v500 as i64).wrapping_add(10_i64))));
            return Some(1043);
        }
        1043 => {
            return Some(if (((l.v500 as i64).wrapping_add(12_i64)) < (l.v958 as i64)) { 1044 } else { 1045 });
        }
        1044 => {
            l.v940 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(12_i64)))) as u64);
            return Some(1045);
        }
        1045 => {
            l.v961 = (((0.0_f64).to_bits() as i64) as f64);
            l.v960 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (((l.v500 as i64).wrapping_add(13_i64)) < (l.v958 as i64)) { 1046 } else { 1047 });
        }
        1046 => {
            l.v960 = ((l.v957.wrapping_add(((l.v500 as i64).wrapping_add(13_i64)))) as f64);
            return Some(1047);
        }
        1047 => {
            l.v501 = (((l.v500 as i64) | 14_i64) as u64);
            return Some(if ((l.v501 as i64) < (l.v958 as i64)) { 1048 } else { 1049 });
        }
        1048 => {
            l.v961 = ((l.v957.wrapping_add((l.v501 as i64))) as f64);
            return Some(1049);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            l.v502 = ((l.v936 as i64) ^ ((l.v479 as i64) ^ 8387220255154660723_i64));
            l.v503 = (((l.v936 as i64) ^ 7237128888997146477_i64).wrapping_add(((l.v935 as i64) ^ 8317987319222330741_i64)));
            l.v504 = ((l.v502.wrapping_add(((l.v935 as i64) ^ 7816392313619706465_i64))) as u64);
            l.v505 = (l.v503 ^ ((((l.v936 as i64) ^ 7237128888997146477_i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v506 = (((l.v504 as i64) ^ ((l.v502 as u64).rotate_left(16_i64 as u32) as i64)) as u64);
            l.v507 = ((l.v505.wrapping_add((l.v504 as i64))) as u64);
            l.v508 = (((l.v506 as i64).wrapping_add(((l.v503 as u64).rotate_left(32_i64 as u32) as i64))) as u64);
            l.v509 = (((l.v507 as i64) ^ ((l.v505 as u64).rotate_left(17_i64 as u32) as i64)) as u64);
            let _ = (0_i64, (((l.v506 as i64) as u64).rotate_left(21_i64 as u32) as i64));
            l.v511 = (((l.v479 as i64) ^ (l.v508 as i64)) as u64);
            l.v512 = (0_i64 ^ ((l.v508 as i64) ^ 576460752303423488_i64));
            l.v513 = (((l.v509 as i64).wrapping_add((l.v511 as i64))) as u64);
            l.v514 = (l.v512.wrapping_add((((l.v507 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v515 = ((l.v513 as i64) ^ (((l.v509 as i64) as u64).rotate_left(13_i64 as u32) as i64));
            l.v516 = (l.v514 ^ ((l.v512 as u64).rotate_left(16_i64 as u32) as i64));
            l.v517 = (l.v515.wrapping_add(l.v514));
            l.v518 = (l.v516.wrapping_add((((l.v513 as i64) as u64).rotate_left(32_i64 as u32) as i64)));
            l.v519 = (l.v517 ^ ((l.v515 as u64).rotate_left(17_i64 as u32) as i64));
            l.v520 = (l.v518 ^ ((l.v516 as u64).rotate_left(21_i64 as u32) as i64));
            l.v521 = (l.v519.wrapping_add((l.v518 ^ 576460752303423488_i64)));
            l.v522 = (l.v520.wrapping_add((((l.v517 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
            l.v523 = (l.v521 ^ ((l.v519 as u64).rotate_left(13_i64 as u32) as i64));
            l.v524 = (l.v522 ^ ((l.v520 as u64).rotate_left(16_i64 as u32) as i64));
            l.v525 = (l.v523.wrapping_add(l.v522));
            l.v526 = (l.v524.wrapping_add(((l.v521 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v527 = (l.v525 ^ ((l.v523 as u64).rotate_left(17_i64 as u32) as i64));
            l.v528 = (l.v526 ^ ((l.v524 as u64).rotate_left(21_i64 as u32) as i64));
            l.v529 = (l.v527.wrapping_add(l.v526));
            l.v530 = (l.v528.wrapping_add(((l.v525 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v531 = (l.v529 ^ ((l.v527 as u64).rotate_left(13_i64 as u32) as i64));
            l.v532 = (l.v530 ^ ((l.v528 as u64).rotate_left(16_i64 as u32) as i64));
            l.v533 = (l.v531.wrapping_add(l.v530));
            l.v534 = (l.v532.wrapping_add(((l.v529 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v535 = (l.v533 ^ ((l.v531 as u64).rotate_left(17_i64 as u32) as i64));
            l.v536 = (l.v534 ^ ((l.v532 as u64).rotate_left(21_i64 as u32) as i64));
            l.v537 = (l.v536.wrapping_add(((l.v533 as u64).rotate_left(32_i64 as u32) as i64)));
            l.v538 = ((l.v535.wrapping_add(l.v534)) ^ ((l.v535 as u64).rotate_left(13_i64 as u32) as i64));
            l.v539 = (((l.v538.wrapping_add(l.v537)) ^ (((l.v538 as u64).rotate_left(17_i64 as u32) as i64) ^ ((((l.v537 ^ ((l.v536 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((l.v538.wrapping_add(l.v537)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
            l.v540 = (((l.v539 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v541 = (_mm_cvtsi32_si128(&[((l.v539 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v542 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v541 as i64), (l.v541 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v543 = 0_i64;
            l.v544 = (l.v539 as i64);
            return Some(1051);
        }
        1051 => {
            return Some(if true { 1052 } else { 1069 });
        }
        1052 => {
            l.v545 = ((0_i64.wrapping_add(1_i64)) & l.v544);
            l.v546 = (_mm_loadu_si128(&[((0_i64.wrapping_add(0_i64)).wrapping_add(l.v545))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v546 as i64), (l.v542 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1053 } else { 1064 });
        }
        1053 => {
            return Some(1054);
        }
        1054 => {
            return Some(if true { 1055 } else { 1062 });
        }
        1055 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v547 = (-160_i64.wrapping_mul(((0_i64.wrapping_add(1_i64)) & (l.v545.wrapping_add(0_i64)))));
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_add((l.v547.wrapping_sub(160_i64)))) == (l.v479 as i64)) { 1056 } else { 1058 });
        }
        1056 => {
            return Some(1062);
        }
        1057 => {
            return Some(1058);
        }
        1058 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1059 } else { 1061 });
        }
        1059 => {
            return Some(1065);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            return Some(1054);
        }
        1062 => {
            l.v548 = (l.v547.wrapping_add((0_i64.wrapping_add(0_i64))));
            return Some(1090);
        }
        1063 => {
            return Some(1064);
        }
        1064 => {
            return Some(1065);
        }
        1065 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v546 as i64), -1_i64])]) != 0_i64) { 1066 } else { 1068 });
        }
        1066 => {
            return Some(1069);
        }
        1067 => {
            return Some(1068);
        }
        1068 => {
            l.v544 = (l.v543.wrapping_add((l.v545.wrapping_add(16_i64))));
            l.v543 = (l.v543 as i64).wrapping_add(16_i64);
            return Some(1051);
        }
        1069 => {
            return Some(if ((0_i64.wrapping_add(2_i64)) != 0_i64) { 1070 } else { 1075 });
        }
        1070 => {
            l.v549 = ((l.v977 as i64) as u64);
            return Some(if ((l.v977 as i64) != (l.v975 as i64)) { 1071 } else { 1073 });
        }
        1071 => {
            return Some(1080);
        }
        1072 => {
            return Some(1073);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            let _ = sub_177620(&[(l.v975 as i64)]);
            return Some(1079);
        }
        1075 => {
            let _ = sub_1813c0(&[0_i64, (l.v935 as i64), l.v545, l.v543]);
            l.v549 = ((l.v977 as i64) as u64);
            return Some(if ((l.v977 as i64) == (l.v975 as i64)) { 1076 } else { 1078 });
        }
        1076 => {
            return Some(1074);
        }
        1077 => {
            return Some(1078);
        }
        1078 => {
            return Some(1079);
        }
        1079 => {
            return Some(1080);
        }
        _ => None,
    }
}

// split-helper 28/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part27(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30da80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            let _ = ((l.v976.wrapping_add((l.v549 as i64))), (l.v479 as i64));
            l.v977 = (((l.v549 as i64).wrapping_add(1_i64)) as u64);
            return Some(if ((l.v479 as i64) >= (l.v962 as i64)) { 1081 } else { 1082 });
        }
        1081 => {
            l.v551 = 1_i64;
            l.v550 = 0_i64;
            let _ = (0_i64, 0_i64);
            return Some(1083);
        }
        1082 => {
            let _ = sub_30da80(&[l.v959, ((l.v930 as i64).wrapping_add(((168_i64.wrapping_mul((l.v479 as i64))).wrapping_add(40_i64)))), ((l.v930 as i64).wrapping_add(((168_i64.wrapping_mul((l.v479 as i64))).wrapping_add(48_i64))))]);
            l.v550 = (l.v959.wrapping_add(0_i64));
            l.v551 = (l.v959.wrapping_add(1_i64));
            let _ = (0_i64, (l.v959.wrapping_add(2_i64)));
            return Some(1083);
        }
        1083 => {
            l.v552 = (0_i64.wrapping_add(0_i64));
            l.v553 = ((0_i64.wrapping_add(1_i64)) & (l.v539 as i64));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((0_i64.wrapping_add(0_i64)).wrapping_add(l.v553))])]));
            return Some(if (0_i64 == 0_i64) { 1084 } else { 1087 });
        }
        1084 => {
            let _ = (0_i64, 16_i64);
            return Some(1085);
        }
        1085 => {
            l.v553 = ((0_i64.wrapping_add(1_i64)) & (0_i64.wrapping_add(l.v553)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((0_i64.wrapping_add(0_i64)).wrapping_add(l.v553))])]));
            let _ = (0_i64, 16_i64);
            return Some(if (0_i64 == 0_i64) { 1085 } else { 1086 });
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((0_i64.wrapping_add(1_i64)) & (l.v553.wrapping_add(0_i64))));
            l.v556 = (((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v556 as i64) >= 0_i64) { 1088 } else { 1089 });
        }
        1088 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(0_i64.wrapping_add(0_i64))])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v556 = (((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)) as i8);
            return Some(1089);
        }
        1089 => {
            l.v557 = ((0_i64.wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64)));
            let _ = (((0_i64.wrapping_add(0_i64)).wrapping_add(0_i64)), (l.v540 as i64));
            let _ = ((l.v552.wrapping_add((l.v557.wrapping_add(16_i64)))), (l.v540 as i64));
            let _ = (0_i64, (0_i64.wrapping_neg()));
            l.v548 = (l.v552.wrapping_add((160_i64.wrapping_mul(0_i64))));
            let _ = ((l.v548.wrapping_sub(160_i64)), (l.v479 as i64));
            let _ = ((l.v548.wrapping_sub(152_i64)), l.v550);
            let _ = ((l.v548.wrapping_sub(144_i64)), l.v551);
            let _ = ((l.v548.wrapping_sub(136_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(128_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(120_i64)), 4_i64);
            let _ = ((l.v548.wrapping_sub(112_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(96_i64)), 8_i64);
            let _ = ((l.v548.wrapping_sub(88_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(80_i64)), (l.v479 as i64));
            let _ = ((l.v548.wrapping_sub(72_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(56_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(40_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(24_i64)), 0_i64);
            let _ = ((l.v548.wrapping_sub(16_i64)), 8_i64);
            let _ = ((l.v548.wrapping_sub(8_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), _mm_sub_epi64(&[_mm_load_si128(&[(0_i64.wrapping_add(2_i64))]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((l.v556 as i64) & 1_i64)]), 0_i64, 2_i64])]));
            return Some(1090);
        }
        1090 => {
            l.v558 = 3_i64;
            l.v559 = ((l.v941 as i64) as u64);
            l.v560 = ((l.v925 as i64) as f64);
            l.v561 = ((l.v927 as i64) as f64);
            l.v562 = ((l.v933 as i64) as f64);
            l.v563 = ((l.v932 as i64) as f64);
            l.v564 = ((l.v943 as i64) as f64);
            l.v565 = (((l.v971 as i64).wrapping_add(0_i64)) as f64);
            l.v566 = ((l.v940 as i64) as f64);
            l.v567 = (l.v942 as f64);
            l.v568 = ((l.v961 as i64) as f64);
            l.v569 = ((l.v960 as i64) as f64);
            l.v570 = l.v980;
            l.v571 = ((l.v979 as i64) as u64);
            l.v572 = l.v981;
            l.v573 = ((l.v920 as i64) as i8);
            return Some(1091);
        }
        1091 => {
            l.v574 = ((l.v559 as i64) as u64);
            return Some(if (l.v572 != -1_i64) { 1092 } else { 1096 });
        }
        1092 => {
            let _ = (0_i64, (l.v955 as i64));
            return Some(if ((l.v559 as i64) >= (l.v955 as i64)) { 1093 } else { 1095 });
        }
        1093 => {
            return Some(1784);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            l.v574 = ((l.v954.wrapping_add((l.v559 as i64))) as u64);
            return Some(1096);
        }
        1096 => {
            l.v49 = ((3_i64.wrapping_mul((l.v574 as i64))) as u64);
            return Some(if ((l.v573 as i64) != 0_i64) { 1097 } else { 1104 });
        }
        1097 => {
            return Some(if ((l.v49 as i64) >= (l.v571 as i64)) { 1098 } else { 1099 });
        }
        1098 => {
            let _ = sub_172658(&[(l.v49 as i64), (l.v571 as i64), 0_i64]);
            return Some(1099);
        }
        1099 => {
            return Some(if (((l.v49 as i64).wrapping_add(1_i64)) >= (l.v571 as i64)) { 1100 } else { 1101 });
        }
        1100 => {
            let _ = sub_172658(&[((l.v49 as i64).wrapping_add(1_i64)), (l.v571 as i64), 0_i64]);
            return Some(1101);
        }
        1101 => {
            return Some(if (((l.v49 as i64).wrapping_add(2_i64)) >= (l.v571 as i64)) { 1102 } else { 1103 });
        }
        1102 => {
            let _ = sub_172658(&[((l.v49 as i64).wrapping_add(2_i64)), (l.v571 as i64), 0_i64]);
            return Some(1103);
        }
        1103 => {
            l.v575 = ((l.v570.wrapping_add((3_i64.wrapping_mul((l.v574 as i64))))) as f64);
            l.v576 = ((l.v570.wrapping_add(((3_i64.wrapping_mul((l.v574 as i64))).wrapping_add(1_i64)))) as f64);
            l.v577 = ((l.v570.wrapping_add(((3_i64.wrapping_mul((l.v574 as i64))).wrapping_add(2_i64)))) as f64);
            l.v578 = ((((l.v564 as i64).wrapping_mul((l.v577 as i64))).wrapping_add((((l.v561 as i64).wrapping_mul((l.v576 as i64))).wrapping_add(((((l.v970 as i64).wrapping_add(0_i64)).wrapping_mul((l.v575 as i64))).wrapping_add((l.v566 as i64))))))) as f64);
            l.v579 = ((((l.v565 as i64).wrapping_mul((l.v577 as i64))).wrapping_add((((l.v563 as i64).wrapping_mul((l.v576 as i64))).wrapping_add(((((l.v963 as i64).wrapping_add(0_i64)).wrapping_mul((l.v575 as i64))).wrapping_add((l.v569 as i64))))))) as f64);
            l.v580 = ((((l.v577 as i64).wrapping_mul((l.v567 as i64))).wrapping_add((((l.v576 as i64).wrapping_mul((l.v562 as i64))).wrapping_add((((l.v575 as i64).wrapping_mul((l.v560 as i64))).wrapping_add((l.v568 as i64))))))) as f64);
            return Some(1111);
        }
        1104 => {
            return Some(if ((l.v49 as i64) >= (l.v571 as i64)) { 1105 } else { 1106 });
        }
        1105 => {
            let _ = sub_172658(&[(l.v49 as i64), (l.v571 as i64), 0_i64]);
            return Some(1106);
        }
        1106 => {
            return Some(if (((l.v49 as i64).wrapping_add(1_i64)) >= (l.v571 as i64)) { 1107 } else { 1108 });
        }
        1107 => {
            let _ = sub_172658(&[((l.v49 as i64).wrapping_add(1_i64)), (l.v571 as i64), 0_i64]);
            return Some(1108);
        }
        1108 => {
            return Some(if (((l.v49 as i64).wrapping_add(2_i64)) >= (l.v571 as i64)) { 1109 } else { 1110 });
        }
        1109 => {
            let _ = sub_172658(&[((l.v49 as i64).wrapping_add(2_i64)), (l.v571 as i64), 0_i64]);
            return Some(1110);
        }
        1110 => {
            l.v578 = ((l.v570.wrapping_add((3_i64.wrapping_mul((l.v574 as i64))))) as f64);
            l.v579 = ((l.v570.wrapping_add(((3_i64.wrapping_mul((l.v574 as i64))).wrapping_add(1_i64)))) as f64);
            l.v580 = ((l.v570.wrapping_add(((3_i64.wrapping_mul((l.v574 as i64))).wrapping_add(2_i64)))) as f64);
            return Some(1111);
        }
        1111 => {
            l.v581 = (l.v548.wrapping_sub(8_i64));
            return Some(if (l.v581 == (l.v548.wrapping_sub(24_i64))) { 1112 } else { 1113 });
        }
        1112 => {
            let _ = ((l.n as i64), (l.v559 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v580 as i64));
            let _ = ((l.v923 as i64), (l.v579 as i64));
            l.v994 = ((l.v578 as i64) as f64);
            let _ = sub_177620(&[(l.v548.wrapping_sub(24_i64))]);
            l.v578 = ((l.v994 as i64) as f64);
            l.v579 = ((l.v923 as i64) as f64);
            l.v580 = (l.src as f64);
            l.v559 = ((l.n as i64) as u64);
            l.v573 = ((l.v920 as i64) as i8);
            l.v569 = ((l.v960 as i64) as f64);
            l.v568 = ((l.v961 as i64) as f64);
            l.v567 = (l.v942 as f64);
            l.v566 = ((l.v940 as i64) as f64);
            l.v565 = (((l.v971 as i64).wrapping_add(0_i64)) as f64);
            l.v564 = ((l.v943 as i64) as f64);
            l.v563 = ((l.v932 as i64) as f64);
            l.v562 = ((l.v933 as i64) as f64);
            l.v561 = ((l.v927 as i64) as f64);
            l.v560 = ((l.v925 as i64) as f64);
            return Some(1113);
        }
        1113 => {
            let _ = (((l.v548.wrapping_sub(16_i64)).wrapping_add((8_i64.wrapping_mul(l.v581)))), (l.v578 as i64));
            l.v582 = (l.v581.wrapping_add(1_i64));
            let _ = ((l.v548.wrapping_sub(8_i64)), (l.v581.wrapping_add(1_i64)));
            return Some(if ((l.v548.wrapping_sub(72_i64)) <= (l.v578 as i64)) { 1114 } else { 1122 });
        }
        1114 => {
            return Some(if ((l.v578 as i64) > (l.v548.wrapping_sub(48_i64))) { 1115 } else { 1117 });
        }
        1115 => {
            return Some(1126);
        }
        1116 => {
            return Some(1117);
        }
        1117 => {
            return Some(1118);
        }
        1118 => {
            return Some(if (l.v582 == (l.v548.wrapping_sub(24_i64))) { 1119 } else { 1121 });
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part28(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_177620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            let _ = ((l.n as i64), (l.v559 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v580 as i64));
            let _ = ((l.v923 as i64), (l.v579 as i64));
            let _ = sub_177620(&[(l.v548.wrapping_sub(24_i64))]);
            l.v579 = ((l.v923 as i64) as f64);
            l.v580 = (l.src as f64);
            l.v559 = ((l.n as i64) as u64);
            l.v573 = ((l.v920 as i64) as i8);
            l.v569 = ((l.v960 as i64) as f64);
            l.v568 = ((l.v961 as i64) as f64);
            l.v567 = (l.v942 as f64);
            l.v566 = ((l.v940 as i64) as f64);
            l.v565 = (((l.v971 as i64).wrapping_add(0_i64)) as f64);
            l.v564 = ((l.v943 as i64) as f64);
            l.v563 = ((l.v932 as i64) as f64);
            l.v562 = ((l.v933 as i64) as f64);
            l.v561 = ((l.v927 as i64) as f64);
            l.v560 = ((l.v925 as i64) as f64);
            return Some(1121);
        }
        1121 => {
            return Some(1130);
        }
        1122 => {
            let _ = ((l.v548.wrapping_sub(72_i64)), (l.v578 as i64));
            return Some(if ((l.v578 as i64) <= (l.v548.wrapping_sub(48_i64))) { 1123 } else { 1125 });
        }
        1123 => {
            return Some(1118);
        }
        1124 => {
            return Some(1125);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            let _ = ((l.v548.wrapping_sub(48_i64)), (l.v578 as i64));
            return Some(if (l.v582 == (l.v548.wrapping_sub(24_i64))) { 1127 } else { 1129 });
        }
        1127 => {
            return Some(1120);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            return Some(1130);
        }
        1130 => {
            let _ = (((l.v548.wrapping_sub(16_i64)).wrapping_add(((8_i64.wrapping_mul(l.v581)).wrapping_add(8_i64)))), (l.v579 as i64));
            l.v583 = (l.v581.wrapping_add(2_i64));
            let _ = ((l.v548.wrapping_sub(8_i64)), (l.v581.wrapping_add(2_i64)));
            return Some(if ((l.v548.wrapping_sub(64_i64)) <= (l.v579 as i64)) { 1131 } else { 1139 });
        }
        1131 => {
            return Some(if ((l.v579 as i64) > (l.v548.wrapping_sub(40_i64))) { 1132 } else { 1134 });
        }
        1132 => {
            return Some(1143);
        }
        1133 => {
            return Some(1134);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            return Some(if (l.v583 == (l.v548.wrapping_sub(24_i64))) { 1136 } else { 1138 });
        }
        1136 => {
            return Some(1137);
        }
        1137 => {
            let _ = ((l.n as i64), (l.v559 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v580 as i64));
            let _ = sub_177620(&[(l.v548.wrapping_sub(24_i64))]);
            l.v580 = (l.src as f64);
            l.v559 = ((l.n as i64) as u64);
            l.v573 = ((l.v920 as i64) as i8);
            l.v569 = ((l.v960 as i64) as f64);
            l.v568 = ((l.v961 as i64) as f64);
            l.v567 = (l.v942 as f64);
            l.v566 = ((l.v940 as i64) as f64);
            l.v565 = (((l.v971 as i64).wrapping_add(0_i64)) as f64);
            l.v564 = ((l.v943 as i64) as f64);
            l.v563 = ((l.v932 as i64) as f64);
            l.v562 = ((l.v933 as i64) as f64);
            l.v561 = ((l.v927 as i64) as f64);
            l.v560 = ((l.v925 as i64) as f64);
            return Some(1138);
        }
        1138 => {
            return Some(1147);
        }
        1139 => {
            let _ = ((l.v548.wrapping_sub(64_i64)), (l.v579 as i64));
            return Some(if ((l.v579 as i64) <= (l.v548.wrapping_sub(40_i64))) { 1140 } else { 1142 });
        }
        1140 => {
            return Some(1135);
        }
        1141 => {
            return Some(1142);
        }
        1142 => {
            return Some(1143);
        }
        1143 => {
            let _ = ((l.v548.wrapping_sub(40_i64)), (l.v579 as i64));
            return Some(if (l.v583 == (l.v548.wrapping_sub(24_i64))) { 1144 } else { 1146 });
        }
        1144 => {
            return Some(1137);
        }
        1145 => {
            return Some(1146);
        }
        1146 => {
            return Some(1147);
        }
        1147 => {
            let _ = (((l.v548.wrapping_sub(16_i64)).wrapping_add(((8_i64.wrapping_mul(l.v581)).wrapping_add(16_i64)))), (l.v580 as i64));
            let _ = ((l.v548.wrapping_sub(8_i64)), (l.v581.wrapping_add(3_i64)));
            return Some(if ((l.v548.wrapping_sub(56_i64)) <= (l.v580 as i64)) { 1148 } else { 1152 });
        }
        1148 => {
            return Some(if ((l.v580 as i64) > (l.v548.wrapping_sub(32_i64))) { 1149 } else { 1151 });
        }
        1149 => {
            return Some(1154);
        }
        1150 => {
            return Some(1151);
        }
        1151 => {
            return Some(1156);
        }
        1152 => {
            let _ = ((l.v548.wrapping_sub(56_i64)), (l.v580 as i64));
            return Some(if ((l.v580 as i64) > (l.v548.wrapping_sub(32_i64))) { 1153 } else { 1155 });
        }
        1153 => {
            return Some(1154);
        }
        1154 => {
            let _ = ((l.v548.wrapping_sub(32_i64)), (l.v580 as i64));
            return Some(1155);
        }
        1155 => {
            return Some(1156);
        }
        1156 => {
            l.v559 = (l.v559 as i64).wrapping_add(1_i64) as u64;
            return Some(if (((l.v558.wrapping_neg()).wrapping_neg()) == 0_i64) { 1157 } else { 1165 });
        }
        1157 => {
            let _ = (0_i64.wrapping_add(0_i64));
            return Some(if (((l.v941 as i64).wrapping_add(5_i64)) >= (l.v972 as i64)) { 1158 } else { 1160 });
        }
        1158 => {
            return Some(947);
        }
        1159 => {
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part29(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            l.v941 = ((l.v941 as i64).wrapping_add(3_i64) as u64);
            return Some(if (((l.v950 as i64).wrapping_add(0_i64)) >= (l.v929 as i64)) { 1161 } else { 1163 });
        }
        1161 => {
            return Some(947);
        }
        1162 => {
            return Some(1163);
        }
        1163 => {
            return Some(958);
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            return Some(1091);
        }
        1166 => {
            return Some(958);
        }
        1167 => {
            return Some(1168);
        }
        1168 => {
            return Some(1169);
        }
        1169 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1170 } else { 1172 });
        }
        1170 => {
            return Some(856);
        }
        1171 => {
            return Some(1172);
        }
        1172 => {
            l.v462 = (l.v462.wrapping_add(((8_i64.wrapping_mul(l.v466)).wrapping_add(632_i64))));
            return Some(916);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(1175);
        }
        1175 => {
            return Some(856);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            return Some(1178);
        }
        1178 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1179 } else { 1181 });
        }
        1179 => {
            return Some(891);
        }
        1180 => {
            return Some(1181);
        }
        1181 => {
            l.v436 = (((l.v436 as i64).wrapping_add(((8_i64.wrapping_mul(l.v440)).wrapping_add(632_i64)))) as u64);
            return Some(871);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            return Some(1186);
        }
        1185 => {
            return Some(857);
        }
        1186 => {
            let _ = ((l.dest.wrapping_add(0_i64)), l.v433);
            return Some(if (l.v956 > 0_i64) { 1187 } else { 1188 });
        }
        1187 => {
            let _ = free(&[l.v957]);
            return Some(1188);
        }
        1188 => {
            l.v921 = ((((((l.v921 as i64) >> 8) << 8) | (((l.v947 as i64) as u8) as i64))) as u128);
            return Some(689);
        }
        1189 => {
            return Some(1190);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            return Some(if ((l.v920 as i64) == 0_i64) { 1192 } else { 1194 });
        }
        1192 => {
            return Some(813);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            let _ = ((l.v920 as i64), ((l.v920 as i64).wrapping_sub(1_i64)));
            l.v403 = (l.v406.wrapping_add(((8_i64.wrapping_mul(l.v409)).wrapping_add(632_i64))));
            return Some(800);
        }
        1195 => {
            return Some(1196);
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            return Some(690);
        }
        1198 => {
            return Some(1199);
        }
        1199 => {
            return Some(1201);
        }
        _ => None,
    }
}

// split-helper 31/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part30(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            l.v368 = (l.v913 as i64);
            return Some(1201);
        }
        1201 => {
            return Some(1203);
        }
        1202 => {
            return Some(675);
        }
        1203 => {
            return Some(if (l.ptr == 0_i64) { 1204 } else { 1206 });
        }
        1204 => {
            return Some(670);
        }
        1205 => {
            return Some(1206);
        }
        1206 => {
            l.ptr = (l.ptr.wrapping_sub(1_i64));
            l.v365 = ((l.v917.wrapping_add(0_i64)).wrapping_add((l.v368.wrapping_add(79_i64))));
            return Some(673);
        }
        1207 => {
            return Some(673);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            return Some(1210);
        }
        1210 => {
            l.v987 = 0_i64;
            l.v988 = 8_i64;
            l.v989 = (0_i64 as u64);
            return Some(668);
        }
        1211 => {
            return Some(1212);
        }
        1212 => {
            return Some(1213);
        }
        1213 => {
            return Some(if (l.ptr == 0_i64) { 1214 } else { 1216 });
        }
        1214 => {
            return Some(1210);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.ptr = (l.ptr.wrapping_sub(1_i64));
            l.v349 = ((l.v917.wrapping_add(0_i64)).wrapping_add((l.v352.wrapping_add(79_i64))));
            return Some(655);
        }
        1217 => {
            return Some(1218);
        }
        1218 => {
            return Some(1220);
        }
        1219 => {
            return Some(517);
        }
        1220 => {
            l.v61 = (l.v58.wrapping_add(12_i64));
            l.v62 = ((l.v58.wrapping_add(2_i64)) as u64);
            l.v63 = (((l.v62 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v62 as i64) >= 10_i64) { 1221 } else { 1222 });
        }
        1221 => {
            l.v62 = (10_i64 as u64);
            return Some(1222);
        }
        1222 => {
            l.v64 = ((l.v63 as i64).wrapping_neg());
            l.v65 = (memcmp(&[0_i64, (l.v58.wrapping_add(1_i64)), (l.v62 as i64)]) as i32);
            return Some(if ((l.v65 as i64) != 0_i64) { 1223 } else { 1224 });
        }
        1223 => {
            l.v64 = (l.v65 as i64);
            return Some(1224);
        }
        1224 => {
            l.v66 = (((if (l.v64 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v64 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v60 = (l.v60 as i64).wrapping_add(1_i64) as i64;
            l.v59 = (l.v59 as i64).wrapping_sub(24_i64);
            l.v58 = l.v61;
            return Some(if ((l.v66 as i64) == 1_i64) { 1225 } else { 1227 });
        }
        1225 => {
            return Some(519);
        }
        1226 => {
            return Some(1227);
        }
        1227 => {
            return Some(if ((l.v66 as i64) != 0_i64) { 1228 } else { 1230 });
        }
        1228 => {
            return Some(521);
        }
        1229 => {
            return Some(1230);
        }
        1230 => {
            l.v56 = ((l.v917.wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul(l.v60))));
            return Some(if (l.v924 == -1_i64) { 1231 } else { 1233 });
        }
        1231 => {
            return Some(528);
        }
        1232 => {
            return Some(1233);
        }
        1233 => {
            return Some(1234);
        }
        1234 => {
            return Some(if (l.v56 != 0_i64) { 1235 } else { 1238 });
        }
        1235 => {
            l.v57 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(if (l.v56 == 4_i64) { 1236 } else { 1237 });
        }
        1236 => {
            let _ = ((l.v57 as i64), (l.v56.wrapping_add(8_i64)));
            return Some(1237);
        }
        1237 => {
            return Some(1239);
        }
        1238 => {
            l.v57 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1239);
        }
        1239 => {
            let _ = (((l.v963 as i64).wrapping_add(0_i64)), (l.v946.wrapping_add(0_i64)));
            l.v69 = (((1.288229753919426e-231_f64).to_bits() as i64) as f64);
            let _ = (((l.v970 as i64).wrapping_add(0_i64)), ((1.288229753919426e-231_f64).to_bits() as i64));
            let _ = ((l.v920 as i64), 0_i64);
            l.v70 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1240);
        }
        _ => None,
    }
}

// split-helper 32/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part31(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __readfsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __readfsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __writefsqword = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1846ab0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            return Some(if (2_i64 != 0_i64) { 1241 } else { 1699 });
        }
        1241 => {
            return Some(if (((l.v70 as i64) == ((0.0_f64).to_bits() as i64)) || ((l.v70 as i64) == (l.v69 as i64))) { 1242 } else { 1249 });
        }
        1242 => {
            return Some(if ((l.v57 as i64) == ((0.0_f64).to_bits() as i64)) { 1243 } else { 1245 });
        }
        1243 => {
            return Some(601);
        }
        1244 => {
            return Some(1245);
        }
        1245 => {
            l.v71 = ((l.v57 as i64).wrapping_add(16_i64));
            return Some(if (l.v71 == 0_i64) { 1246 } else { 1248 });
        }
        1246 => {
            return Some(601);
        }
        1247 => {
            return Some(1248);
        }
        1248 => {
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v57 as i64).wrapping_add(8_i64)));
            let _ = (((l.v950 as i64).wrapping_add(0_i64)), ((l.src.wrapping_add(0_i64)).wrapping_add((32_i64.wrapping_mul(l.v71)))));
            l.v57 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1250);
        }
        1249 => {
            let _ = (((l.v950 as i64).wrapping_add(0_i64)), (l.v69 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), (l.v70 as i64));
            return Some(1250);
        }
        1250 => {
            let _ = (((l.v990 as i64).wrapping_add(0_i64)), (l.v920 as i64));
            let _ = ((l.v923 as i64), (l.v57 as i64));
            return Some(if (__readfsbyte(&[4294967288_i64]) == 1_i64) { 1251 } else { 1252 });
        }
        1251 => {
            l.v72 = __readfsqword(&[4294967272_i64]);
            l.v73 = (__readfsqword(&[4294967280_i64]) as u64);
            return Some(1253);
        }
        1252 => {
            l.v72 = sub_1846ab0(&[]);
            let _ = __writefsqword(&[4294967280_i64, (l.v73 as i64)]);
            let _ = __writefsbyte(&[4294967288_i64, 1_i64]);
            return Some(1253);
        }
        1253 => {
            let _ = __writefsqword(&[4294967272_i64, (l.v72.wrapping_add(1_i64))]);
            l.v986 = (((0.0_f64).to_bits() as i64) as f64);
            l.v982 = (0_i64 as i128);
            l.v983 = (_mm_load_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
            l.v984 = l.v72;
            l.v985 = ((l.v73 as i64) as u64);
            l.v74 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.src.wrapping_add(0_i64)) != 5_i64) { 1254 } else { 1256 });
        }
        1254 => {
            return Some(1279);
        }
        1255 => {
            return Some(1256);
        }
        1256 => {
            l.v75 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v75 == 0_i64) { 1257 } else { 1259 });
        }
        1257 => {
            return Some(1279);
        }
        1258 => {
            return Some(1259);
        }
        1259 => {
            l.v76 = ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(1260);
        }
        1260 => {
            l.v77 = (l.v75.wrapping_add(360_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v75.wrapping_add(626_i64)));
            l.v78 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v917.wrapping_add(0_i64)) as u32) as i64)))));
            l.v79 = -1_i64;
            return Some(1261);
        }
        1261 => {
            return Some(if (l.v78 == 0_i64) { 1262 } else { 1268 });
        }
        1262 => {
            l.v79 = (l.v917.wrapping_add(0_i64));
            return Some(1263);
        }
        1263 => {
            l.v74 = (l.src.wrapping_add(0_i64));
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1264 } else { 1266 });
        }
        1264 => {
            return Some(1279);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            l.v75 = (l.v75.wrapping_add(((8_i64.wrapping_mul(l.v79)).wrapping_add(632_i64))));
            return Some(1260);
        }
        1267 => {
            return Some(1268);
        }
        1268 => {
            l.v80 = (l.v77.wrapping_add(24_i64));
            l.v81 = ((l.v77.wrapping_add(16_i64)) as u64);
            l.v82 = (((l.v81 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v81 as i64) >= 8_i64) { 1269 } else { 1270 });
        }
        1269 => {
            l.v81 = (8_i64 as u64);
            return Some(1270);
        }
        1270 => {
            l.v83 = ((l.v82 as i64).wrapping_neg());
            l.v84 = (memcmp(&[0_i64, (l.v77.wrapping_add(8_i64)), (l.v81 as i64)]) as i32);
            return Some(if ((l.v84 as i64) != 0_i64) { 1271 } else { 1272 });
        }
        1271 => {
            l.v83 = (l.v84 as i64);
            return Some(1272);
        }
        1272 => {
            l.v85 = (((if (l.v83 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v83 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v79 = (l.v79 as i64).wrapping_add(1_i64) as i64;
            l.v78 = (l.v78 as i64).wrapping_sub(24_i64);
            l.v77 = l.v80;
            return Some(if ((l.v85 as i64) == 1_i64) { 1261 } else { 1273 });
        }
        1273 => {
            return Some(if ((l.v85 as i64) != 0_i64) { 1274 } else { 1276 });
        }
        1274 => {
            return Some(1263);
        }
        1275 => {
            return Some(1276);
        }
        1276 => {
            l.v86 = (32_i64.wrapping_mul(l.v79));
            l.v74 = (l.src.wrapping_add(0_i64));
            return Some(if ((l.v75.wrapping_add(l.v86)) == 4_i64) { 1277 } else { 1278 });
        }
        1277 => {
            let _ = sub_57c430(&[0_i64, (l.v86.wrapping_add((l.v75.wrapping_add(8_i64))))]);
            l.v74 = (l.src.wrapping_add(0_i64));
            return Some(1280);
        }
        1278 => {
            return Some(1279);
        }
        1279 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            return Some(1280);
        }
        _ => None,
    }
}

// split-helper 33/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1280..1320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part32(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            return Some(if ((l.v74 == 5_i64) && (({ l.v87 = (l.v74.wrapping_add(1_i64)); (l.v87 as i64) }) != 0_i64)) { 1281 } else { 1301 });
        }
        1281 => {
            l.v88 = (l.v74.wrapping_add(2_i64));
            return Some(1282);
        }
        1282 => {
            l.v89 = (l.v87.wrapping_add(360_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v87.wrapping_add(626_i64)));
            l.v90 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v917.wrapping_add(0_i64)) as u32) as i64)))));
            l.v91 = -1_i64;
            return Some(1283);
        }
        1283 => {
            return Some(if (l.v90 == 0_i64) { 1284 } else { 1290 });
        }
        1284 => {
            l.v91 = (l.v917.wrapping_add(0_i64));
            return Some(1285);
        }
        1285 => {
            l.v74 = (l.src.wrapping_add(0_i64));
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1286 } else { 1288 });
        }
        1286 => {
            return Some(1302);
        }
        1287 => {
            return Some(1288);
        }
        1288 => {
            l.v87 = (l.v87.wrapping_add(((8_i64.wrapping_mul(l.v91)).wrapping_add(632_i64))));
            return Some(1282);
        }
        1289 => {
            return Some(1290);
        }
        1290 => {
            l.v92 = (l.v89.wrapping_add(24_i64));
            l.v93 = ((l.v89.wrapping_add(16_i64)) as u64);
            l.v94 = (((l.v93 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v93 as i64) >= 8_i64) { 1291 } else { 1292 });
        }
        1291 => {
            l.v93 = (8_i64 as u64);
            return Some(1292);
        }
        1292 => {
            l.v95 = ((l.v94 as i64).wrapping_neg());
            l.v96 = (memcmp(&[0_i64, (l.v89.wrapping_add(8_i64)), (l.v93 as i64)]) as i32);
            return Some(if ((l.v96 as i64) != 0_i64) { 1293 } else { 1294 });
        }
        1293 => {
            l.v95 = (l.v96 as i64);
            return Some(1294);
        }
        1294 => {
            l.v97 = (((if (l.v95 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v95 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v91 = (l.v91 as i64).wrapping_add(1_i64) as i64;
            l.v90 = (l.v90 as i64).wrapping_sub(24_i64);
            l.v89 = l.v92;
            return Some(if ((l.v97 as i64) == 1_i64) { 1283 } else { 1295 });
        }
        1295 => {
            return Some(if ((l.v97 as i64) != 0_i64) { 1296 } else { 1298 });
        }
        1296 => {
            return Some(1285);
        }
        1297 => {
            return Some(1298);
        }
        1298 => {
            l.v99 = (32_i64.wrapping_mul(l.v91));
            l.v98 = (l.v87.wrapping_add((l.v99.wrapping_add(8_i64))));
            return Some(if ((l.v87.wrapping_add(l.v99)) != 4_i64) { 1299 } else { 1300 });
        }
        1299 => {
            l.v98 = 0_i64;
            return Some(1300);
        }
        1300 => {
            l.v74 = (l.src.wrapping_add(0_i64));
            return Some(1303);
        }
        1301 => {
            return Some(1302);
        }
        1302 => {
            l.v98 = 0_i64;
            return Some(1303);
        }
        1303 => {
            let _ = ((l.v918.wrapping_add(0_i64)), l.v98);
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), (l.v74.wrapping_add(4_i64)));
            let _ = ((l.v920 as i64), ((l.v920 as i64).wrapping_add(1_i64)));
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), ((0.0_f64).to_bits() as i64));
            let _ = ((l.v917.wrapping_add(0_i64)), 0_i64);
            return Some(1304);
        }
        1304 => {
            let _ = ((l.v921 as i64), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.n as i64), (0_i64.wrapping_add(1_i64)));
            return Some(1305);
        }
        1305 => {
            return Some(1306);
        }
        1306 => {
            return Some(if (2_i64 != 0_i64) { 1307 } else { 1655 });
        }
        1307 => {
            return Some(1308);
        }
        1308 => {
            return Some(if true { 1309 } else { 1645 });
        }
        1309 => {
            l.v100 = (l.v917.wrapping_add(0_i64));
            return Some(if (((l.v917.wrapping_add(0_i64)) == 0_i64) || ((l.v917.wrapping_add(0_i64)) == l.ptr)) { 1310 } else { 1312 });
        }
        1310 => {
            return Some(1645);
        }
        1311 => {
            return Some(1312);
        }
        1312 => {
            let _ = ((l.v917.wrapping_add(0_i64)), ((l.v917.wrapping_add(0_i64)).wrapping_add(32_i64)));
            return Some(if (l.v100 != 5_i64) { 1313 } else { 1315 });
        }
        1313 => {
            return Some(1308);
        }
        1314 => {
            return Some(1315);
        }
        1315 => {
            return Some(1316);
        }
        1316 => {
            l.v102 = ((l.v100.wrapping_add(1_i64)) as f64);
            return Some(if ((l.v102 as i64) == ((0.0_f64).to_bits() as i64)) { 1317 } else { 1319 });
        }
        1317 => {
            return Some(1308);
        }
        1318 => {
            return Some(1319);
        }
        1319 => {
            l.v103 = (l.v100.wrapping_add(2_i64));
            l.v915 = l.v103;
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), (l.v102 as i64));
            return Some(1320);
        }
        _ => None,
    }
}

// split-helper 34/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1320..1360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part33(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1320 => {
            l.v104 = ((l.v102 as i64).wrapping_add(360_i64));
            l.v913 = (((l.v102 as i64).wrapping_add(626_i64)) as u64);
            l.v105 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v106 = -1_i64;
            return Some(1321);
        }
        1321 => {
            return Some(if (l.v105 == 0_i64) { 1322 } else { 1328 });
        }
        1322 => {
            l.v106 = (l.v913 as i64);
            return Some(1323);
        }
        1323 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1324 } else { 1326 });
        }
        1324 => {
            return Some(1305);
        }
        1325 => {
            return Some(1326);
        }
        1326 => {
            l.v102 = (((l.v102 as i64).wrapping_add(((8_i64.wrapping_mul(l.v106)).wrapping_add(632_i64)))) as f64);
            return Some(1320);
        }
        1327 => {
            return Some(1328);
        }
        1328 => {
            l.v107 = (l.v104.wrapping_add(24_i64));
            l.v108 = ((l.v104.wrapping_add(16_i64)) as u64);
            l.v109 = (((l.v108 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v108 as i64) >= 7_i64) { 1329 } else { 1330 });
        }
        1329 => {
            l.v108 = (7_i64 as u64);
            return Some(1330);
        }
        1330 => {
            l.v110 = ((l.v109 as i64).wrapping_neg());
            l.v111 = (memcmp(&[0_i64, (l.v104.wrapping_add(8_i64)), (l.v108 as i64)]) as i32);
            return Some(if ((l.v111 as i64) != 0_i64) { 1331 } else { 1332 });
        }
        1331 => {
            l.v110 = (l.v111 as i64);
            return Some(1332);
        }
        1332 => {
            l.v112 = (((if (l.v110 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v110 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v106 = (l.v106 as i64).wrapping_add(1_i64) as i64;
            l.v105 = (l.v105 as i64).wrapping_sub(24_i64);
            l.v104 = l.v107;
            return Some(if ((l.v112 as i64) == 1_i64) { 1321 } else { 1333 });
        }
        1333 => {
            return Some(if ((l.v112 as i64) != 0_i64) { 1334 } else { 1336 });
        }
        1334 => {
            return Some(1323);
        }
        1335 => {
            return Some(1336);
        }
        1336 => {
            l.v113 = (32_i64.wrapping_mul(l.v106));
            return Some(if (((l.v102 as i64).wrapping_add(l.v113)) != 2_i64) { 1337 } else { 1339 });
        }
        1337 => {
            return Some(1308);
        }
        1338 => {
            return Some(1339);
        }
        1339 => {
            return Some(if (((l.v102 as i64).wrapping_add((l.v113.wrapping_add(8_i64)))) != 0_i64) { 1340 } else { 1342 });
        }
        1340 => {
            return Some(1308);
        }
        1341 => {
            return Some(1342);
        }
        1342 => {
            l.v114 = ((l.v113.wrapping_add(((l.v102 as i64).wrapping_add(16_i64)))) as u64);
            return Some(if (((l.n as i64) == 0_i64) || ((l.v114 as i64) >= (l.v921 as i64))) { 1343 } else { 1345 });
        }
        1343 => {
            return Some(1308);
        }
        1344 => {
            return Some(1345);
        }
        1345 => {
            let _ = ((l.dest.wrapping_add(0_i64)), ((l.n as i64).wrapping_add((32_i64.wrapping_mul((l.v114 as i64))))));
            l.v115 = l.v915;
            l.v116 = (((l.v916 as i64).wrapping_add(0_i64)) as f64);
            return Some(1346);
        }
        1346 => {
            l.v117 = ((l.v116 as i64).wrapping_add(360_i64));
            l.v913 = (((l.v116 as i64).wrapping_add(626_i64)) as u64);
            l.v118 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v119 = -1_i64;
            return Some(1347);
        }
        1347 => {
            return Some(if (l.v118 == 0_i64) { 1348 } else { 1354 });
        }
        1348 => {
            l.v119 = (l.v913 as i64);
            return Some(1349);
        }
        1349 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1350 } else { 1352 });
        }
        1350 => {
            return Some(1305);
        }
        1351 => {
            return Some(1352);
        }
        1352 => {
            l.v116 = (((l.v116 as i64).wrapping_add(((8_i64.wrapping_mul(l.v119)).wrapping_add(632_i64)))) as f64);
            return Some(1346);
        }
        1353 => {
            return Some(1354);
        }
        1354 => {
            l.v120 = (l.v117.wrapping_add(24_i64));
            l.v121 = ((l.v117.wrapping_add(16_i64)) as u64);
            l.v122 = (((l.v121 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v121 as i64) >= 6_i64) { 1355 } else { 1356 });
        }
        1355 => {
            l.v121 = (6_i64 as u64);
            return Some(1356);
        }
        1356 => {
            l.v123 = ((l.v122 as i64).wrapping_neg());
            l.v124 = (memcmp(&[0_i64, (l.v117.wrapping_add(8_i64)), (l.v121 as i64)]) as i32);
            return Some(if ((l.v124 as i64) != 0_i64) { 1357 } else { 1358 });
        }
        1357 => {
            l.v123 = (l.v124 as i64);
            return Some(1358);
        }
        1358 => {
            l.v125 = (((if (l.v123 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v123 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v119 = (l.v119 as i64).wrapping_add(1_i64) as i64;
            l.v118 = (l.v118 as i64).wrapping_sub(24_i64);
            l.v117 = l.v120;
            return Some(if ((l.v125 as i64) == 1_i64) { 1347 } else { 1359 });
        }
        1359 => {
            return Some(if ((l.v125 as i64) != 0_i64) { 1360 } else { 1362 });
        }
        _ => None,
    }
}

// split-helper 35/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1360..1400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part34(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1360 => {
            return Some(1349);
        }
        1361 => {
            return Some(1362);
        }
        1362 => {
            l.v126 = (32_i64.wrapping_mul(l.v119));
            return Some(if (((l.v116 as i64).wrapping_add(l.v126)) != 5_i64) { 1363 } else { 1365 });
        }
        1363 => {
            return Some(1308);
        }
        1364 => {
            return Some(1365);
        }
        1365 => {
            l.v127 = (l.v126.wrapping_add((l.v116 as i64)));
            l.v128 = (l.v127.wrapping_add(8_i64));
            return Some(if (l.v128 == 0_i64) { 1366 } else { 1368 });
        }
        1366 => {
            return Some(1308);
        }
        1367 => {
            return Some(1368);
        }
        1368 => {
            l.v129 = (l.v127.wrapping_add(16_i64));
            return Some(1369);
        }
        1369 => {
            l.v130 = (l.v128.wrapping_add(360_i64));
            l.v913 = ((l.v128.wrapping_add(626_i64)) as u64);
            l.v131 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v132 = -1_i64;
            return Some(1370);
        }
        1370 => {
            return Some(if (l.v131 == 0_i64) { 1371 } else { 1377 });
        }
        1371 => {
            l.v132 = (l.v913 as i64);
            return Some(1372);
        }
        1372 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1373 } else { 1375 });
        }
        1373 => {
            return Some(1305);
        }
        1374 => {
            return Some(1375);
        }
        1375 => {
            l.v128 = (l.v128.wrapping_add(((8_i64.wrapping_mul(l.v132)).wrapping_add(632_i64))));
            return Some(1369);
        }
        1376 => {
            return Some(1377);
        }
        1377 => {
            l.v133 = (l.v130.wrapping_add(24_i64));
            l.v134 = ((l.v130.wrapping_add(16_i64)) as u64);
            l.v135 = (((l.v134 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v134 as i64) >= 4_i64) { 1378 } else { 1379 });
        }
        1378 => {
            l.v134 = (4_i64 as u64);
            return Some(1379);
        }
        1379 => {
            l.v136 = ((l.v135 as i64).wrapping_neg());
            l.v137 = (memcmp(&[0_i64, (l.v130.wrapping_add(8_i64)), (l.v134 as i64)]) as i32);
            return Some(if ((l.v137 as i64) != 0_i64) { 1380 } else { 1381 });
        }
        1380 => {
            l.v136 = (l.v137 as i64);
            return Some(1381);
        }
        1381 => {
            l.v138 = (((if (l.v136 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v136 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v132 = (l.v132 as i64).wrapping_add(1_i64) as i64;
            l.v131 = (l.v131 as i64).wrapping_sub(24_i64);
            l.v130 = l.v133;
            return Some(if ((l.v138 as i64) == 1_i64) { 1370 } else { 1382 });
        }
        1382 => {
            l.v139 = ((if ((l.v138 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v140 = (((l.v916 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (!((l.v139 as i64) != 0_i64)) { 1383 } else { 1385 });
        }
        1383 => {
            return Some(1372);
        }
        1384 => {
            return Some(1385);
        }
        1385 => {
            l.v141 = (32_i64.wrapping_mul(l.v132));
            return Some(if (((l.v128.wrapping_add(l.v141)) != 2_i64) || ((l.v128.wrapping_add((l.v141.wrapping_add(8_i64)))) != 0_i64)) { 1386 } else { 1388 });
        }
        1386 => {
            return Some(1308);
        }
        1387 => {
            return Some(1388);
        }
        1388 => {
            l.v929 = ((l.v128.wrapping_add((l.v141.wrapping_add(16_i64)))) as u64);
            return Some(1389);
        }
        1389 => {
            return Some(if true { 1390 } else { 1407 });
        }
        1390 => {
            l.v142 = ((l.v140 as i64).wrapping_add(360_i64));
            l.v143 = ((l.v140 as i64) as f64);
            l.v144 = ((l.v140 as i64).wrapping_add(626_i64));
            l.v145 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v144))));
            l.v146 = -1_i64;
            return Some(1391);
        }
        1391 => {
            return Some(if (l.v145 == 0_i64) { 1392 } else { 1394 });
        }
        1392 => {
            l.v146 = l.v144;
            return Some(1403);
        }
        1393 => {
            return Some(1394);
        }
        1394 => {
            l.v147 = (l.v142.wrapping_add(24_i64));
            l.v148 = ((l.v142.wrapping_add(16_i64)) as u64);
            l.v149 = (((l.v148 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v148 as i64) >= 6_i64) { 1395 } else { 1396 });
        }
        1395 => {
            l.v148 = (6_i64 as u64);
            return Some(1396);
        }
        1396 => {
            l.v150 = ((l.v149 as i64).wrapping_neg());
            l.v151 = (memcmp(&[0_i64, (l.v142.wrapping_add(8_i64)), (l.v148 as i64)]) as i32);
            return Some(if ((l.v151 as i64) != 0_i64) { 1397 } else { 1398 });
        }
        1397 => {
            l.v150 = (l.v151 as i64);
            return Some(1398);
        }
        1398 => {
            l.v152 = (((if (l.v150 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v150 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v146 = (l.v146 as i64).wrapping_add(1_i64) as i64;
            l.v145 = (l.v145 as i64).wrapping_sub(24_i64);
            l.v142 = l.v147;
            return Some(if ((l.v152 as i64) == 1_i64) { 1391 } else { 1399 });
        }
        1399 => {
            return Some(if ((l.v152 as i64) == 0_i64) { 1400 } else { 1402 });
        }
        _ => None,
    }
}

// split-helper 36/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1400..1440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part35(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1400 => {
            l.v153 = ((32_i64.wrapping_mul(l.v146)).wrapping_add((l.v143 as i64)));
            return Some(1408);
        }
        1401 => {
            return Some(1402);
        }
        1402 => {
            return Some(1403);
        }
        1403 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1404 } else { 1406 });
        }
        1404 => {
            return Some(1407);
        }
        1405 => {
            return Some(1406);
        }
        1406 => {
            l.v140 = (((l.v143 as i64).wrapping_add(((8_i64.wrapping_mul(l.v146)).wrapping_add(632_i64)))) as f64);
            return Some(1389);
        }
        1407 => {
            l.v153 = 0_i64;
            return Some(1408);
        }
        1408 => {
            return Some(if (l.v153 == 0_i64) { 1409 } else { 1410 });
        }
        1409 => {
            l.v153 = 0_i64;
            return Some(1410);
        }
        1410 => {
            return Some(if (l.v153 != 5_i64) { 1411 } else { 1413 });
        }
        1411 => {
            return Some(1308);
        }
        1412 => {
            return Some(1413);
        }
        1413 => {
            l.v154 = (l.v153.wrapping_add(1_i64));
            return Some(if (l.v154 == 0_i64) { 1414 } else { 1416 });
        }
        1414 => {
            return Some(1308);
        }
        1415 => {
            return Some(1416);
        }
        1416 => {
            l.v155 = (l.v153.wrapping_add(2_i64));
            return Some(1417);
        }
        1417 => {
            l.v156 = (l.v154.wrapping_add(360_i64));
            l.v913 = ((l.v154.wrapping_add(626_i64)) as u64);
            l.v157 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v158 = -1_i64;
            return Some(1418);
        }
        1418 => {
            return Some(if (l.v157 == 0_i64) { 1419 } else { 1425 });
        }
        1419 => {
            l.v158 = (l.v913 as i64);
            return Some(1420);
        }
        1420 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1421 } else { 1423 });
        }
        1421 => {
            return Some(1305);
        }
        1422 => {
            return Some(1423);
        }
        1423 => {
            l.v154 = (l.v154.wrapping_add(((8_i64.wrapping_mul(l.v158)).wrapping_add(632_i64))));
            return Some(1417);
        }
        1424 => {
            return Some(1425);
        }
        1425 => {
            l.v159 = (l.v156.wrapping_add(24_i64));
            l.v160 = ((l.v156.wrapping_add(16_i64)) as u64);
            l.v161 = (((l.v160 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v160 as i64) >= 4_i64) { 1426 } else { 1427 });
        }
        1426 => {
            l.v160 = (4_i64 as u64);
            return Some(1427);
        }
        1427 => {
            l.v162 = ((l.v161 as i64).wrapping_neg());
            l.v163 = (memcmp(&[0_i64, (l.v156.wrapping_add(8_i64)), (l.v160 as i64)]) as i32);
            return Some(if ((l.v163 as i64) != 0_i64) { 1428 } else { 1429 });
        }
        1428 => {
            l.v162 = (l.v163 as i64);
            return Some(1429);
        }
        1429 => {
            l.v164 = (((if (l.v162 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v162 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v158 = (l.v158 as i64).wrapping_add(1_i64) as i64;
            l.v157 = (l.v157 as i64).wrapping_sub(24_i64);
            l.v156 = l.v159;
            return Some(if ((l.v164 as i64) == 1_i64) { 1418 } else { 1430 });
        }
        1430 => {
            return Some(if ((l.v164 as i64) != 0_i64) { 1431 } else { 1433 });
        }
        1431 => {
            return Some(1420);
        }
        1432 => {
            return Some(1433);
        }
        1433 => {
            l.v165 = (32_i64.wrapping_mul(l.v158));
            return Some(if ((l.v154.wrapping_add(l.v165)) != 3_i64) { 1434 } else { 1436 });
        }
        1434 => {
            return Some(1308);
        }
        1435 => {
            return Some(1436);
        }
        1436 => {
            l.v166 = (l.v154.wrapping_add((l.v165.wrapping_add(16_i64))));
            l.v167 = (l.v154.wrapping_add((l.v165.wrapping_add(24_i64))));
            return Some(if (l.v167 == 5_i64) { 1437 } else { 1442 });
        }
        1437 => {
            return Some(if (bcmp(&[l.v166, 0_i64, 5_i64]) != 0_i64) { 1438 } else { 1440 });
        }
        1438 => {
            return Some(1308);
        }
        1439 => {
            return Some(1440);
        }
        _ => None,
    }
}

// split-helper 37/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1440..1480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part36(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1440 => {
            l.v915 = (((((l.v915 as i64) >> 32) << 32) | ((115_i64 as u32) as i64)));
            return Some(1441);
        }
        1441 => {
            l.v168 = 3_i64;
            return Some(1452);
        }
        1442 => {
            return Some(if (l.v167 != 8_i64) { 1443 } else { 1448 });
        }
        1443 => {
            return Some(if ((l.v167 == 11_i64) && (bcmp(&[l.v166, 0_i64, 11_i64]) == 0_i64)) { 1444 } else { 1446 });
        }
        1444 => {
            l.v915 = (((((l.v915 as i64) >> 32) << 32) | ((116_i64 as u32) as i64)));
            return Some(1441);
        }
        1445 => {
            return Some(1446);
        }
        1446 => {
            return Some(1308);
        }
        1447 => {
            return Some(1448);
        }
        1448 => {
            return Some(if (l.v166 != 7957695015159099250_i64) { 1449 } else { 1451 });
        }
        1449 => {
            return Some(1308);
        }
        1450 => {
            return Some(1451);
        }
        1451 => {
            l.v915 = (((((l.v915 as i64) >> 32) << 32) | ((114_i64 as u32) as i64)));
            l.v168 = 4_i64;
            return Some(1452);
        }
        1452 => {
            l.v925 = (l.v168 as f64);
            l.v169 = ((l.dest.wrapping_add(0_i64)) as i8);
            return Some(if ((l.dest.wrapping_add(0_i64)) != 5_i64) { 1453 } else { 1455 });
        }
        1453 => {
            return Some(1478);
        }
        1454 => {
            return Some(1455);
        }
        1455 => {
            l.v170 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v170 == 0_i64) { 1456 } else { 1458 });
        }
        1456 => {
            return Some(1478);
        }
        1457 => {
            return Some(1458);
        }
        1458 => {
            l.v913 = ((((((l.v913 as i64) >> 8) << 8) | ((5_i64 as u8) as i64))) as u64);
            l.v171 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(1459);
        }
        1459 => {
            l.v172 = (l.v170.wrapping_add(360_i64));
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), (l.v170.wrapping_add(626_i64)));
            l.v173 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v916 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v174 = -1_i64;
            return Some(1460);
        }
        1460 => {
            return Some(if (l.v173 == 0_i64) { 1461 } else { 1467 });
        }
        1461 => {
            l.v174 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v169 = ((l.v913 as i64) as i8);
            return Some(1462);
        }
        1462 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1463 } else { 1465 });
        }
        1463 => {
            return Some(1478);
        }
        1464 => {
            return Some(1465);
        }
        1465 => {
            l.v170 = (l.v170.wrapping_add(((8_i64.wrapping_mul(l.v174)).wrapping_add(632_i64))));
            return Some(1459);
        }
        1466 => {
            return Some(1467);
        }
        1467 => {
            l.v175 = (l.v172.wrapping_add(24_i64));
            l.v176 = ((l.v172.wrapping_add(16_i64)) as u64);
            l.v177 = (((l.v176 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v176 as i64) >= 5_i64) { 1468 } else { 1469 });
        }
        1468 => {
            l.v176 = (5_i64 as u64);
            return Some(1469);
        }
        1469 => {
            l.v178 = ((l.v177 as i64).wrapping_neg());
            l.v179 = (memcmp(&[0_i64, (l.v172.wrapping_add(8_i64)), (l.v176 as i64)]) as i32);
            return Some(if ((l.v179 as i64) != 0_i64) { 1470 } else { 1471 });
        }
        1470 => {
            l.v178 = (l.v179 as i64);
            return Some(1471);
        }
        1471 => {
            l.v180 = (((if (l.v178 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v178 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v174 = (l.v174 as i64).wrapping_add(1_i64) as i64;
            l.v173 = (l.v173 as i64).wrapping_sub(24_i64);
            l.v172 = l.v175;
            return Some(if ((l.v180 as i64) == 1_i64) { 1460 } else { 1472 });
        }
        1472 => {
            l.v139 = ((if ((l.v180 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v169 = ((l.v913 as i64) as i8);
            return Some(if (!((l.v139 as i64) != 0_i64)) { 1473 } else { 1475 });
        }
        1473 => {
            return Some(1462);
        }
        1474 => {
            return Some(1475);
        }
        1475 => {
            l.v181 = (32_i64.wrapping_mul(l.v174));
            return Some(if (((l.v170.wrapping_add(l.v181)) == 2_i64) && ((l.v170.wrapping_add((l.v181.wrapping_add(8_i64)))) == 0_i64)) { 1476 } else { 1477 });
        }
        1476 => {
            let _ = sub_57c730(&[0_i64, (l.v947 as i64), ((l.v963 as i64).wrapping_add(0_i64)), l.v928, (l.v181.wrapping_add((l.v170.wrapping_add(16_i64))))]);
            l.v169 = ((l.dest.wrapping_add(0_i64)) as i8);
            return Some(1479);
        }
        1477 => {
            return Some(1478);
        }
        1478 => {
            let _ = ((0_i64.wrapping_add(0_i64)), -1_i64);
            return Some(1479);
        }
        1479 => {
            l.v182 = -1_i64;
            return Some(if ((l.v169 as i64) == 5_i64) { 1480 } else { 1505 });
        }
        _ => None,
    }
}

// split-helper 38/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1480..1520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part37(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpunord_sd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1480 => {
            l.v183 = ((l.dest.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v183 != 0_i64) { 1481 } else { 1504 });
        }
        1481 => {
            l.v184 = ((l.dest.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(1482);
        }
        1482 => {
            return Some(if (2_i64 != 0_i64) { 1483 } else { 1503 });
        }
        1483 => {
            l.v185 = (l.v183.wrapping_add(360_i64));
            l.v913 = ((l.v183.wrapping_add(626_i64)) as u64);
            l.v186 = (3_i64.wrapping_mul((8_i64.wrapping_mul((l.v913 as i64)))));
            l.v187 = -1_i64;
            return Some(1484);
        }
        1484 => {
            return Some(if (l.v186 == 0_i64) { 1485 } else { 1487 });
        }
        1485 => {
            l.v187 = (l.v913 as i64);
            return Some(1498);
        }
        1486 => {
            return Some(1487);
        }
        1487 => {
            l.v188 = (l.v185.wrapping_add(24_i64));
            l.v189 = ((l.v185.wrapping_add(16_i64)) as u64);
            l.v190 = (((l.v189 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v189 as i64) >= 6_i64) { 1488 } else { 1489 });
        }
        1488 => {
            l.v189 = (6_i64 as u64);
            return Some(1489);
        }
        1489 => {
            l.v191 = ((l.v190 as i64).wrapping_neg());
            l.v192 = (memcmp(&[0_i64, (l.v185.wrapping_add(8_i64)), (l.v189 as i64)]) as i32);
            return Some(if ((l.v192 as i64) != 0_i64) { 1490 } else { 1491 });
        }
        1490 => {
            l.v191 = (l.v192 as i64);
            return Some(1491);
        }
        1491 => {
            l.v193 = (((if (l.v191 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v191 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v187 = (l.v187 as i64).wrapping_add(1_i64) as i64;
            l.v186 = (l.v186 as i64).wrapping_sub(24_i64);
            l.v185 = l.v188;
            return Some(if ((l.v193 as i64) == 1_i64) { 1484 } else { 1492 });
        }
        1492 => {
            return Some(if ((l.v193 as i64) == 0_i64) { 1493 } else { 1497 });
        }
        1493 => {
            l.v194 = (32_i64.wrapping_mul(l.v187));
            l.v182 = -1_i64;
            return Some(if (((l.v183.wrapping_add(l.v194)) == 2_i64) && ((l.v183.wrapping_add((l.v194.wrapping_add(8_i64)))) == 0_i64)) { 1494 } else { 1495 });
        }
        1494 => {
            let _ = sub_57c730(&[l.v959, (l.v947 as i64), ((l.v963 as i64).wrapping_add(0_i64)), l.v928, (l.v194.wrapping_add((l.v183.wrapping_add(16_i64))))]);
            l.v182 = (l.v959.wrapping_add(0_i64));
            return Some(1495);
        }
        1495 => {
            return Some(1506);
        }
        1496 => {
            return Some(1497);
        }
        1497 => {
            return Some(1498);
        }
        1498 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1499 } else { 1501 });
        }
        1499 => {
            l.v183 = (l.v183.wrapping_add(((8_i64.wrapping_mul(l.v187)).wrapping_add(632_i64))));
            return Some(1482);
        }
        1500 => {
            return Some(1501);
        }
        1501 => {
            return Some(1503);
        }
        1502 => {
            return Some(1482);
        }
        1503 => {
            l.v182 = -1_i64;
            return Some(1504);
        }
        1504 => {
            return Some(1505);
        }
        1505 => {
            return Some(1506);
        }
        1506 => {
            l.v196 = (0_i64.wrapping_add(1_i64));
            l.v195 = (0_i64.wrapping_add(0_i64));
            l.v197 = (l.v959.wrapping_add(1_i64));
            return Some(if (((0_i64.wrapping_add(0_i64)) != -1_i64) && (l.v182 != -1_i64)) { 1507 } else { 1638 });
        }
        1507 => {
            l.v198 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(2_i64)) == 0_i64) { 1508 } else { 1515 });
        }
        1508 => {
            return Some(if (l.v182 != 0_i64) { 1509 } else { 1510 });
        }
        1509 => {
            let _ = free(&[(l.v959.wrapping_add(1_i64))]);
            return Some(1510);
        }
        1510 => {
            return Some(if (l.v195 != 0_i64) { 1511 } else { 1513 });
        }
        1511 => {
            return Some(1642);
        }
        1512 => {
            return Some(1513);
        }
        1513 => {
            return Some(1308);
        }
        1514 => {
            return Some(1515);
        }
        1515 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), (l.v959.wrapping_add(2_i64)));
            l.v199 = (((0_i64.wrapping_add(1_i64)).wrapping_add(((8_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))).wrapping_sub(8_i64)))) as i128);
            l.v200 = (fmax(&[(l.v986 as i64), ((l.v199 as i64).wrapping_add(0_i64))]) as f64);
            let _ = (((l.v199 as i64).wrapping_add(0_i64)), (_mm_cmpunord_sd(&[(l.v199 as i64), (l.v199 as i64)]).wrapping_add(0_i64)));
            let _ = ((l.v986 as i64), ((((l.v199 as i64).wrapping_add(0_i64)) & (l.v986 as i64)) | ((!((l.v199 as i64).wrapping_add(0_i64))) & (l.v200 as i64))));
            l.v201 = (4_i64.wrapping_mul((0_i64.wrapping_add(2_i64))));
            let _ = ((l.v921 as i64), sub_308640(&[(4_i64.wrapping_mul((0_i64.wrapping_add(2_i64)))), 4_i64]));
            return Some(if ((l.v921 as i64) == 0_i64) { 1516 } else { 1518 });
        }
        1516 => {
            return Some(1537);
        }
        1517 => {
            return Some(1518);
        }
        1518 => {
            return Some(if (((l.v198 as i64) < 4_i64) || ((l.v196 < ((l.v921 as i64).wrapping_add(l.v201))) && ((l.v921 as i64) < (l.v196.wrapping_add((l.v198 as i64)))))) { 1519 } else { 1521 });
        }
        1519 => {
            l.v202 = (0_i64 as u64);
            l.v203 = ((l.v921 as i64) as f64);
            return Some(1525);
        }
        _ => None,
    }
}

// split-helper 39/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1520..1560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part38(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtpd_ps = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1520 => {
            return Some(1521);
        }
        1521 => {
            l.v202 = ((((l.v970 as i64).wrapping_add(0_i64)) & (l.v198 as i64)) as u64);
            l.v211 = (0_i64 as u64);
            l.v203 = ((l.v921 as i64) as f64);
            return Some(1522);
        }
        1522 => {
            let _ = (((l.v203 as i64).wrapping_add((2_i64.wrapping_mul((l.v211 as i64))))), _mm_unpacklo_pd(&[_mm_cvtpd_ps(&[(l.v196.wrapping_add(({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v211 as i64).wrapping_div(_d) } })))]), _mm_cvtpd_ps(&[(l.v196.wrapping_add((({ let _d = 2_i64; if _d == 0 { 0_i64 } else { (l.v211 as i64).wrapping_div(_d) } }).wrapping_add(2_i64))))])]));
            l.v211 = ((l.v211 as i64).wrapping_add(8_i64) as u64);
            return Some(if (((2_i64.wrapping_mul((l.v198 as i64))) & 2305843009213693944_i64) != (l.v211 as i64)) { 1522 } else { 1523 });
        }
        1523 => {
            return Some(if ((l.v198 as i64) != (l.v202 as i64)) { 1524 } else { 1534 });
        }
        1524 => {
            return Some(1525);
        }
        1525 => {
            l.v204 = ((l.v202 as i64) as u64);
            l.v205 = (((l.v198 as i64) & 3_i64) as u64);
            return Some(if (((l.v198 as i64) & 3_i64) != 0_i64) { 1526 } else { 1529 });
        }
        1526 => {
            l.v204 = ((l.v202 as i64) as u64);
            return Some(1527);
        }
        1527 => {
            l.v206 = ((l.v196.wrapping_add((l.v204 as i64))) as f32);
            let _ = (((l.v203 as i64).wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v206 as i64));
            l.v205 = (l.v205 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v205 as i64) != 0_i64) { 1527 } else { 1528 });
        }
        1528 => {
            return Some(1529);
        }
        1529 => {
            return Some(if (((l.v202 as i64).wrapping_sub((l.v198 as i64))) <= -4_i64) { 1530 } else { 1533 });
        }
        1530 => {
            return Some(1531);
        }
        1531 => {
            l.v207 = ((l.v196.wrapping_add((l.v204 as i64))) as f32);
            let _ = (((l.v203 as i64).wrapping_add((4_i64.wrapping_mul((l.v204 as i64))))), (l.v207 as i64));
            l.v208 = ((l.v196.wrapping_add(((l.v204 as i64).wrapping_add(1_i64)))) as f32);
            let _ = (((l.v203 as i64).wrapping_add(((4_i64.wrapping_mul((l.v204 as i64))).wrapping_add(4_i64)))), (l.v208 as i64));
            l.v209 = ((l.v196.wrapping_add(((l.v204 as i64).wrapping_add(2_i64)))) as f32);
            let _ = (((l.v203 as i64).wrapping_add(((4_i64.wrapping_mul((l.v204 as i64))).wrapping_add(8_i64)))), (l.v209 as i64));
            l.v210 = ((l.v196.wrapping_add(((l.v204 as i64).wrapping_add(3_i64)))) as f32);
            let _ = (((l.v203 as i64).wrapping_add(((4_i64.wrapping_mul((l.v204 as i64))).wrapping_add(12_i64)))), (l.v210 as i64));
            l.v204 = ((l.v204 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v198 as i64) != (l.v204 as i64)) { 1531 } else { 1532 });
        }
        1532 => {
            return Some(1533);
        }
        1533 => {
            return Some(1534);
        }
        1534 => {
            return Some(if (((l.v916 as i64).wrapping_add(0_i64)) != 0_i64) { 1535 } else { 1557 });
        }
        1535 => {
            l.v201 = (4_i64.wrapping_mul(((l.v916 as i64).wrapping_add(0_i64))));
            l.v913 = (sub_308640(&[(4_i64.wrapping_mul(((l.v916 as i64).wrapping_add(0_i64)))), 4_i64]) as u64);
            return Some(if ((l.v913 as i64) == 0_i64) { 1536 } else { 1540 });
        }
        1536 => {
            return Some(1537);
        }
        1537 => {
            let _ = sub_16c973(&[4_i64, l.v201]);
            return Some(1538);
        }
        1538 => {
            let _ = sub_16c973(&[1_i64, (l.n as i64)]);
            return Some(1539);
        }
        1539 => {
            let _ = sub_172658(&[l.v484, l.v480, 0_i64]);
            return Some(1540);
        }
        1540 => {
            return Some(if ((((l.v916 as i64).wrapping_add(0_i64)) < 4_i64) || ((l.v197 < ((l.v913 as i64).wrapping_add(l.v201))) && ((l.v913 as i64) < (l.v197.wrapping_add(((l.v916 as i64).wrapping_add(0_i64))))))) { 1541 } else { 1543 });
        }
        1541 => {
            l.v212 = (0_i64 as u64);
            return Some(1547);
        }
        1542 => {
            return Some(1543);
        }
        1543 => {
            l.v212 = ((((l.v916 as i64).wrapping_add(0_i64)) & -4_i64) as u64);
            l.v251 = 0_i64;
            return Some(1544);
        }
        1544 => {
            let _ = (((l.v913 as i64).wrapping_add((4_i64.wrapping_mul(l.v251)))), _mm_unpacklo_pd(&[_mm_cvtpd_ps(&[(l.v197.wrapping_add(l.v251))]), _mm_cvtpd_ps(&[(l.v197.wrapping_add((l.v251.wrapping_add(2_i64))))])]));
            l.v251 = (l.v251 as i64).wrapping_add(4_i64);
            return Some(if ((l.v212 as i64) != l.v251) { 1544 } else { 1545 });
        }
        1545 => {
            return Some(if (((l.v916 as i64).wrapping_add(0_i64)) != (l.v212 as i64)) { 1546 } else { 1556 });
        }
        1546 => {
            return Some(1547);
        }
        1547 => {
            l.v213 = ((l.v212 as i64) as u64);
            l.v214 = (((((l.v916 as i64).wrapping_add(0_i64)) as u8) as i64) & 3_i64);
            l.v215 = ((l.v913 as i64) as u64);
            return Some(if ((((((l.v916 as i64).wrapping_add(0_i64)) as u8) as i64) & 3_i64) != 0_i64) { 1548 } else { 1551 });
        }
        1548 => {
            l.v213 = ((l.v212 as i64) as u64);
            return Some(1549);
        }
        1549 => {
            l.v216 = ((l.v197.wrapping_add((l.v213 as i64))) as f32);
            let _ = (((l.v215 as i64).wrapping_add((4_i64.wrapping_mul(0_i64)))), (l.v216 as i64));
            l.v214 = (l.v214 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v214 != 0_i64) { 1549 } else { 1550 });
        }
        1550 => {
            return Some(1551);
        }
        1551 => {
            l.v217 = (((l.v916 as i64).wrapping_add(0_i64)) as f64);
            return Some(if (((l.v212 as i64).wrapping_sub(((l.v916 as i64).wrapping_add(0_i64)))) <= -4_i64) { 1552 } else { 1555 });
        }
        1552 => {
            return Some(1553);
        }
        1553 => {
            l.v218 = ((l.v197.wrapping_add((l.v213 as i64))) as f32);
            let _ = (((l.v215 as i64).wrapping_add((4_i64.wrapping_mul((l.v213 as i64))))), (l.v218 as i64));
            l.v219 = ((l.v197.wrapping_add(((l.v213 as i64).wrapping_add(1_i64)))) as f32);
            let _ = (((l.v215 as i64).wrapping_add(((4_i64.wrapping_mul((l.v213 as i64))).wrapping_add(4_i64)))), (l.v219 as i64));
            l.v220 = ((l.v197.wrapping_add(((l.v213 as i64).wrapping_add(2_i64)))) as f32);
            let _ = (((l.v215 as i64).wrapping_add(((4_i64.wrapping_mul((l.v213 as i64))).wrapping_add(8_i64)))), (l.v220 as i64));
            l.v221 = ((l.v197.wrapping_add(((l.v213 as i64).wrapping_add(3_i64)))) as f32);
            let _ = (((l.v215 as i64).wrapping_add(((4_i64.wrapping_mul((l.v213 as i64))).wrapping_add(12_i64)))), (l.v221 as i64));
            l.v213 = ((l.v213 as i64).wrapping_add(4_i64) as u64);
            return Some(if ((l.v217 as i64) != (l.v213 as i64)) { 1553 } else { 1554 });
        }
        1554 => {
            return Some(1555);
        }
        1555 => {
            return Some(1556);
        }
        1556 => {
            return Some(1558);
        }
        1557 => {
            l.v913 = (4_i64 as u64);
            return Some(1558);
        }
        1558 => {
            l.v222 = sub_177ccd0(&[0_i64, 13_i64]);
            let _ = ((l.n as i64), 6_i64);
            return Some(if (l.v222 != 0_i64) { 1559 } else { 1569 });
        }
        1559 => {
            l.v223 = 0_i64;
            return Some(if (l.v222 != 3_i64) { 1560 } else { 1562 });
        }
        _ => None,
    }
}

// split-helper 40/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1560..1600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part39(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_180c40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1560 => {
            return Some(1570);
        }
        1561 => {
            return Some(1562);
        }
        1562 => {
            l.v48 = (l.v222.wrapping_add(24_i64));
            let _ = ((l.n as i64), l.v48);
            return Some(if (l.v48 < 0_i64) { 1563 } else { 1565 });
        }
        1563 => {
            return Some(1714);
        }
        1564 => {
            return Some(1565);
        }
        1565 => {
            return Some(if (l.v48 != 0_i64) { 1566 } else { 1568 });
        }
        1566 => {
            l.v223 = (l.v222.wrapping_add(16_i64));
            return Some(1570);
        }
        1567 => {
            return Some(1568);
        }
        1568 => {
            let _ = ((l.dest.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.n as i64), 0_i64);
            return Some(1574);
        }
        1569 => {
            l.v223 = 0_i64;
            return Some(1570);
        }
        1570 => {
            let _ = ((l.dest.wrapping_add(0_i64)), sub_308640(&[(l.n as i64), 1_i64]));
            return Some(if ((l.dest.wrapping_add(0_i64)) == 0_i64) { 1571 } else { 1573 });
        }
        1571 => {
            return Some(1538);
        }
        1572 => {
            return Some(1573);
        }
        1573 => {
            let _ = memcpy(&[(l.dest.wrapping_add(0_i64)), l.v223, (l.n as i64)]);
            return Some(1574);
        }
        1574 => {
            let _ = ((l.v224 as i64), sub_5891a0(&[l.v984, (l.v985 as i64), (l.v929 as i64)]));
            l.v226 = (((l.v224 as i64).wrapping_shr((57_i64 as u32))) as u64);
            l.v227 = ((l.v982 as i64) as i128);
            l.v228 = (_mm_cvtsi32_si128(&[((l.v224 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v229 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v228 as i64), (l.v228 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v230 = 0_i64;
            l.v927 = ((l.v224 as i64) as f64);
            return Some(1575);
        }
        1575 => {
            return Some(if true { 1576 } else { 1592 });
        }
        1576 => {
            l.v231 = ((((l.v982 as i64).wrapping_add(1_i64)) & (l.v224 as i64)) as u64);
            l.v232 = (_mm_loadu_si128(&[((l.v982 as i64).wrapping_add((l.v231 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v232 as i64), (l.v229 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1577 } else { 1579 });
        }
        1577 => {
            return Some(1592);
        }
        1578 => {
            return Some(1579);
        }
        1579 => {
            return Some(1580);
        }
        1580 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v232 as i64), -1_i64])]) != 0_i64) { 1581 } else { 1591 });
        }
        1581 => {
            return Some(if (((l.v938 as i64).wrapping_add(0_i64)) == 0_i64) { 1582 } else { 1583 });
        }
        1582 => {
            let _ = sub_180c40(&[(l.v982 as i64), l.v984, l.v230, ((l.v982 as i64).wrapping_add(1_i64))]);
            l.v227 = ((l.v982 as i64) as i128);
            return Some(1583);
        }
        1583 => {
            l.v236 = (((l.v227 as i64).wrapping_add(1_i64)) & (l.v927 as i64));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v227 as i64).wrapping_add((((l.v227 as i64).wrapping_add(1_i64)) & (l.v927 as i64))))])]));
            return Some(if (0_i64 == 0_i64) { 1584 } else { 1587 });
        }
        1584 => {
            l.v252 = 16_i64;
            return Some(1585);
        }
        1585 => {
            l.v236 = (((l.v227 as i64).wrapping_add(1_i64)) & (l.v252.wrapping_add(l.v236)));
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_loadu_si128(&[((l.v227 as i64).wrapping_add(l.v236))])]));
            l.v252 = (l.v252 as i64).wrapping_add(16_i64);
            return Some(if (0_i64 == 0_i64) { 1585 } else { 1586 });
        }
        1586 => {
            return Some(1587);
        }
        1587 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (((l.v227 as i64).wrapping_add(1_i64)) & (l.v236.wrapping_add(0_i64))));
            l.v239 = (((l.v227 as i64).wrapping_add(0_i64)) as i8);
            return Some(if ((l.v239 as i64) >= 0_i64) { 1588 } else { 1589 });
        }
        1588 => {
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[(l.v227 as i64)])]));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v239 = (((l.v227 as i64).wrapping_add(0_i64)) as i8);
            return Some(1589);
        }
        1589 => {
            let _ = (((l.v227 as i64).wrapping_add(0_i64)), (l.v226 as i64));
            let _ = (((l.v227 as i64).wrapping_add(((((l.v227 as i64).wrapping_add(1_i64)) & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), (l.v226 as i64));
            l.v235 = ((l.v227 as i64).wrapping_sub((248_i64.wrapping_mul(0_i64))));
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), (((l.v983 as i64).wrapping_add(0_i64)).wrapping_sub(((l.v239 as i64) & 1_i64))));
            let _ = (((l.v983 as i64).wrapping_add(0_i64)), ((l.v938 as i64).wrapping_add(0_i64)));
            let _ = ((l.v235.wrapping_sub(248_i64)), (l.v929 as i64));
            let _ = ((l.v235.wrapping_sub(240_i64)), -1_i64);
            let _ = ((l.v235.wrapping_sub(160_i64)), -1_i64);
            let _ = ((l.v235.wrapping_sub(80_i64)), -1_i64);
            let _ = (0_i64.wrapping_add(1_i64));
            return Some(1602);
        }
        1590 => {
            return Some(1591);
        }
        1591 => {
            l.v224 = ((l.v230.wrapping_add(((l.v231 as i64).wrapping_add(16_i64)))) as u64);
            l.v230 = (l.v230 as i64).wrapping_add(16_i64);
            return Some(1575);
        }
        1592 => {
            return Some(1593);
        }
        1593 => {
            return Some(if true { 1594 } else { 1601 });
        }
        1594 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v234 = (-248_i64.wrapping_mul((((l.v982 as i64).wrapping_add(1_i64)) & ((l.v231 as i64).wrapping_add(0_i64)))));
            return Some(if (((l.v982 as i64).wrapping_add((l.v234.wrapping_sub(248_i64)))) == (l.v929 as i64)) { 1595 } else { 1597 });
        }
        1595 => {
            return Some(1601);
        }
        1596 => {
            return Some(1597);
        }
        1597 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 1598 } else { 1600 });
        }
        1598 => {
            return Some(1580);
        }
        1599 => {
            return Some(1600);
        }
        _ => None,
    }
}

// split-helper 41/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1600..1640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part40(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1600 => {
            return Some(1593);
        }
        1601 => {
            l.v235 = (l.v234.wrapping_add((l.v982 as i64)));
            return Some(1602);
        }
        1602 => {
            return Some(if (l.v915 == 114_i64) { 1603 } else { 1612 });
        }
        1603 => {
            l.v249 = (l.v235.wrapping_sub(160_i64));
            return Some(if (l.v249 != -1_i64) { 1604 } else { 1611 });
        }
        1604 => {
            return Some(if (l.v249 != 0_i64) { 1605 } else { 1606 });
        }
        1605 => {
            let _ = free(&[(l.v235.wrapping_sub(152_i64))]);
            return Some(1606);
        }
        1606 => {
            return Some(if ((l.v235.wrapping_sub(136_i64)) != 0_i64) { 1607 } else { 1608 });
        }
        1607 => {
            let _ = free(&[(l.v235.wrapping_sub(128_i64))]);
            return Some(1608);
        }
        1608 => {
            return Some(if ((l.v235.wrapping_sub(112_i64)) != 0_i64) { 1609 } else { 1610 });
        }
        1609 => {
            let _ = free(&[(l.v235.wrapping_sub(104_i64))]);
            return Some(1610);
        }
        1610 => {
            return Some(1611);
        }
        1611 => {
            let _ = ((l.v235.wrapping_sub(160_i64)), (l.v198 as i64));
            l.v915 = -88_i64;
            l.v241 = -96_i64;
            l.v242 = -104_i64;
            l.v243 = -112_i64;
            l.v244 = -120_i64;
            l.v245 = -128_i64;
            l.v246 = -136_i64;
            l.v247 = -144_i64;
            l.v248 = -152_i64;
            return Some(1632);
        }
        1612 => {
            return Some(if (l.v915 == 116_i64) { 1613 } else { 1622 });
        }
        1613 => {
            l.v240 = (l.v235.wrapping_sub(240_i64));
            return Some(if (l.v240 != -1_i64) { 1614 } else { 1621 });
        }
        1614 => {
            return Some(if (l.v240 != 0_i64) { 1615 } else { 1616 });
        }
        1615 => {
            let _ = free(&[(l.v235.wrapping_sub(232_i64))]);
            return Some(1616);
        }
        1616 => {
            return Some(if ((l.v235.wrapping_sub(216_i64)) != 0_i64) { 1617 } else { 1618 });
        }
        1617 => {
            let _ = free(&[(l.v235.wrapping_sub(208_i64))]);
            return Some(1618);
        }
        1618 => {
            return Some(if ((l.v235.wrapping_sub(192_i64)) != 0_i64) { 1619 } else { 1620 });
        }
        1619 => {
            let _ = free(&[(l.v235.wrapping_sub(184_i64))]);
            return Some(1620);
        }
        1620 => {
            return Some(1621);
        }
        1621 => {
            let _ = ((l.v235.wrapping_sub(240_i64)), (l.v198 as i64));
            l.v915 = -168_i64;
            l.v241 = -176_i64;
            l.v242 = -184_i64;
            l.v243 = -192_i64;
            l.v244 = -200_i64;
            l.v245 = -208_i64;
            l.v246 = -216_i64;
            l.v247 = -224_i64;
            l.v248 = -232_i64;
            return Some(1631);
        }
        1622 => {
            l.v250 = (l.v235.wrapping_sub(80_i64));
            return Some(if (l.v250 != -1_i64) { 1623 } else { 1630 });
        }
        1623 => {
            return Some(if (l.v250 != 0_i64) { 1624 } else { 1625 });
        }
        1624 => {
            let _ = free(&[(l.v235.wrapping_sub(72_i64))]);
            return Some(1625);
        }
        1625 => {
            return Some(if ((l.v235.wrapping_sub(56_i64)) != 0_i64) { 1626 } else { 1627 });
        }
        1626 => {
            let _ = free(&[(l.v235.wrapping_sub(48_i64))]);
            return Some(1627);
        }
        1627 => {
            return Some(if ((l.v235.wrapping_sub(32_i64)) != 0_i64) { 1628 } else { 1629 });
        }
        1628 => {
            let _ = free(&[(l.v235.wrapping_sub(24_i64))]);
            return Some(1629);
        }
        1629 => {
            return Some(1630);
        }
        1630 => {
            let _ = ((l.v235.wrapping_sub(80_i64)), (l.v198 as i64));
            l.v915 = -8_i64;
            l.v241 = -16_i64;
            l.v242 = -24_i64;
            l.v243 = -32_i64;
            l.v244 = -40_i64;
            l.v245 = -48_i64;
            l.v246 = -56_i64;
            l.v247 = -64_i64;
            l.v248 = -72_i64;
            return Some(1631);
        }
        1631 => {
            return Some(1632);
        }
        1632 => {
            let _ = ((l.v235.wrapping_add(l.v248)), (l.v921 as i64));
            let _ = ((l.v235.wrapping_add(l.v247)), (l.v198 as i64));
            let _ = ((l.v235.wrapping_add(l.v246)), ((l.v916 as i64).wrapping_add(0_i64)));
            let _ = ((l.v235.wrapping_add(l.v245)), (l.v913 as i64));
            let _ = ((l.v235.wrapping_add(l.v244)), ((l.v916 as i64).wrapping_add(0_i64)));
            let _ = ((l.v235.wrapping_add(l.v243)), (l.n as i64));
            let _ = ((l.v235.wrapping_add(l.v242)), (l.dest.wrapping_add(0_i64)));
            let _ = ((l.v235.wrapping_add(l.v241)), (l.n as i64));
            let _ = ((l.v235.wrapping_add(l.v915)), (l.v925 as i64));
            return Some(if (l.v182 != 0_i64) { 1633 } else { 1634 });
        }
        1633 => {
            let _ = free(&[l.v197]);
            return Some(1634);
        }
        1634 => {
            return Some(if (l.v195 != 0_i64) { 1635 } else { 1636 });
        }
        1635 => {
            let _ = free(&[l.v196]);
            return Some(1636);
        }
        1636 => {
            return Some(1304);
        }
        1637 => {
            return Some(1638);
        }
        1638 => {
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub(1_i64)) < -2_i64) { 1639 } else { 1640 });
        }
        1639 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1640);
        }
        _ => None,
    }
}

// split-helper 42/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1640..1680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part41(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1640 => {
            l.v196 = l.v197;
            return Some(if ((l.v182.wrapping_sub(1_i64)) <= -3_i64) { 1641 } else { 1644 });
        }
        1641 => {
            return Some(1642);
        }
        1642 => {
            let _ = free(&[l.v196]);
            return Some(1308);
        }
        1643 => {
            return Some(1644);
        }
        1644 => {
            return Some(1308);
        }
        1645 => {
            return Some(if ((l.v918.wrapping_add(0_i64)) != 0_i64) { 1646 } else { 1653 });
        }
        1646 => {
            l.v100 = ((l.v918.wrapping_add(0_i64)).wrapping_add(1_i64));
            l.v101 = ((l.v918.wrapping_add(0_i64)).wrapping_add(2_i64));
            l.ptr = (l.v100.wrapping_add((4_i64.wrapping_mul(l.v101))));
            return Some(if (l.v101 != 0_i64) { 1647 } else { 1652 });
        }
        1647 => {
            let _ = ((l.v918.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v100.wrapping_add(4_i64)));
            return Some(if (l.v100 != 5_i64) { 1648 } else { 1650 });
        }
        1648 => {
            return Some(1306);
        }
        1649 => {
            return Some(1650);
        }
        1650 => {
            return Some(1316);
        }
        1651 => {
            return Some(1652);
        }
        1652 => {
            return Some(1653);
        }
        1653 => {
            return Some(1655);
        }
        1654 => {
            return Some(1306);
        }
        1655 => {
            return Some(if ((l.src.wrapping_add(0_i64)) != 5_i64) { 1656 } else { 1658 });
        }
        1656 => {
            return Some(1680);
        }
        1657 => {
            return Some(1658);
        }
        1658 => {
            l.v253 = ((l.src.wrapping_add(0_i64)).wrapping_add(1_i64));
            return Some(if (l.v253 == 0_i64) { 1659 } else { 1661 });
        }
        1659 => {
            return Some(1680);
        }
        1660 => {
            return Some(1661);
        }
        1661 => {
            l.v254 = ((l.src.wrapping_add(0_i64)).wrapping_add(2_i64));
            return Some(1662);
        }
        1662 => {
            l.v255 = (l.v253.wrapping_add(360_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), (l.v253.wrapping_add(626_i64)));
            l.v256 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v917.wrapping_add(0_i64)) as u32) as i64)))));
            l.v257 = -1_i64;
            return Some(1663);
        }
        1663 => {
            return Some(if (l.v256 == 0_i64) { 1664 } else { 1670 });
        }
        1664 => {
            l.v257 = (l.v917.wrapping_add(0_i64));
            return Some(1665);
        }
        1665 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 1666 } else { 1668 });
        }
        1666 => {
            return Some(1680);
        }
        1667 => {
            return Some(1668);
        }
        1668 => {
            l.v253 = (l.v253.wrapping_add(((8_i64.wrapping_mul(l.v257)).wrapping_add(632_i64))));
            return Some(1662);
        }
        1669 => {
            return Some(1670);
        }
        1670 => {
            l.v258 = (l.v255.wrapping_add(24_i64));
            l.v259 = ((l.v255.wrapping_add(16_i64)) as u64);
            l.v260 = (((l.v259 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v259 as i64) >= 4_i64) { 1671 } else { 1672 });
        }
        1671 => {
            l.v259 = (4_i64 as u64);
            return Some(1672);
        }
        1672 => {
            l.v261 = ((l.v260 as i64).wrapping_neg());
            l.v262 = (memcmp(&[0_i64, (l.v255.wrapping_add(8_i64)), (l.v259 as i64)]) as i32);
            return Some(if ((l.v262 as i64) != 0_i64) { 1673 } else { 1674 });
        }
        1673 => {
            l.v261 = (l.v262 as i64);
            return Some(1674);
        }
        1674 => {
            l.v263 = (((if (l.v261 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v261 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v257 = (l.v257 as i64).wrapping_add(1_i64) as i64;
            l.v256 = (l.v256 as i64).wrapping_sub(24_i64);
            l.v255 = l.v258;
            return Some(if ((l.v263 as i64) == 1_i64) { 1663 } else { 1675 });
        }
        1675 => {
            return Some(if ((l.v263 as i64) != 0_i64) { 1676 } else { 1678 });
        }
        1676 => {
            return Some(1665);
        }
        1677 => {
            return Some(1678);
        }
        1678 => {
            l.v264 = (32_i64.wrapping_mul(l.v257));
            return Some(if ((l.v253.wrapping_add(l.v264)) != 3_i64) { 1679 } else { 1697 });
        }
        1679 => {
            return Some(1680);
        }
        _ => None,
    }
}

// split-helper 43/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1680..1720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part42(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_579940 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585630 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_585950 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1680 => {
            let _ = ((l.v959.wrapping_add(0_i64)), (l.v990 as i64));
            let _ = ((l.v959.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v953, 0_i64, l.v959]);
            return Some(1681);
        }
        1681 => {
            let _ = sub_585630(&[l.v959, 0_i64, l.v953, (l.v982 as i64)]);
            l.v269 = (l.v959.wrapping_add(0_i64));
            return Some(if ((l.v959.wrapping_add(0_i64)) != 0_i64) { 1682 } else { 1695 });
        }
        1682 => {
            l.v270 = (l.v959.wrapping_add(1_i64));
            return Some(if ((l.v959.wrapping_add(1_i64)) != 0_i64) { 1683 } else { 1694 });
        }
        1683 => {
            l.v271 = (l.v959.wrapping_add(3_i64));
            return Some(if ((l.v959.wrapping_add(3_i64)) != 0_i64) { 1684 } else { 1691 });
        }
        1684 => {
            l.v272 = ((l.v959.wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(l.v959.wrapping_add(0_i64))])])));
            l.v274 = (l.v959.wrapping_add(0_i64));
            return Some(1685);
        }
        1685 => {
            return Some(1686);
        }
        1686 => {
            return Some(if (0_i64 == 0_i64) { 1687 } else { 1689 });
        }
        1687 => {
            l.v276 = (_mm_load_si128(&[l.v272]) as i128);
            l.v274 = (l.v274 as i64).wrapping_sub(3968_i64);
            l.v272 = (l.v272 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v276 as i64)]));
            return Some(1686);
        }
        1688 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1686);
        }
        1689 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v275 = ((0_i64 & (0_i64.wrapping_sub(1_i64))) as i32);
            let _ = sub_585950(&[(l.v274.wrapping_sub(((248_i64.wrapping_mul(0_i64)).wrapping_sub(248_i64))))]);
            let _ = (0_i64, (l.v275 as i64));
            l.v271 = (l.v271 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v271 != 0_i64) { 1685 } else { 1690 });
        }
        1690 => {
            return Some(1691);
        }
        1691 => {
            l.v277 = (((248_i64.wrapping_mul(l.v270)) & -16_i64) as u64);
            return Some(if (((l.v277 as i64).wrapping_add(l.v270)) != -273_i64) { 1692 } else { 1693 });
        }
        1692 => {
            let _ = free(&[(l.v269.wrapping_sub(((l.v277 as i64).wrapping_sub(256_i64))))]);
            return Some(1693);
        }
        1693 => {
            return Some(1694);
        }
        1694 => {
            return Some(1695);
        }
        1695 => {
            let _ = sub_57c6a0(&[0_i64]);
            l.v57 = ((l.v923 as i64) as f64);
            l.v69 = (((l.v950 as i64).wrapping_add(0_i64)) as f64);
            l.v70 = (((l.v939 as i64).wrapping_add(0_i64)) as f64);
            return Some(1240);
        }
        1696 => {
            return Some(1697);
        }
        1697 => {
            return Some(1699);
        }
        1698 => {
            return Some(1240);
        }
        1699 => {
            l.v20 = (l.v253.wrapping_add((l.v264.wrapping_add(24_i64))));
            return Some(if (l.v20 < 0_i64) { 1700 } else { 1702 });
        }
        1700 => {
            return Some(1714);
        }
        1701 => {
            return Some(1702);
        }
        1702 => {
            return Some(if (l.v20 == ((0.0_f64).to_bits() as i64)) { 1703 } else { 1706 });
        }
        1703 => {
            l.v267 = (0_i64.wrapping_add(1_i64));
            return Some(1704);
        }
        1704 => {
            l.v953 = l.v20;
            l.v954 = l.v267;
            l.v955 = (l.v20 as u64);
            return Some(1681);
        }
        1705 => {
            return Some(1706);
        }
        1706 => {
            l.v265 = (l.v253.wrapping_add((l.v264.wrapping_add(16_i64))));
            l.v266 = malloc(&[l.v20]);
            return Some(if (l.v266 != 0_i64) { 1707 } else { 1709 });
        }
        1707 => {
            l.v267 = l.v266;
            let _ = memcpy(&[l.v266, l.v265, l.v20]);
            return Some(1704);
        }
        1708 => {
            return Some(1709);
        }
        1709 => {
            return Some(1710);
        }
        1710 => {
            let _ = sub_16c973(&[1_i64, l.v20]);
            return Some(1711);
        }
        1711 => {
            l.v585 = (l.v778 as f64);
            let _ = sub_579940(&[l.v778, l.v20, l.v48]);
            return Some(1712);
        }
        1712 => {
            l.v586 = ((l.v20.wrapping_shl((7_i64 as u32))) as u64);
            l.v362 = (((l.v950 as i64).wrapping_add(0_i64)) as u64);
            return Some(if (((l.v20.wrapping_shl((7_i64 as u32))) > 9223372036854775800_i64) || (l.v20 > 144115188075855871_i64)) { 1713 } else { 1715 });
        }
        1713 => {
            return Some(1714);
        }
        1714 => {
            let _ = sub_16c9a0(&[(l.v49 as i64), 0_i64, l.v48]);
            return Some(1715);
        }
        1715 => {
            l.v587 = ((l.v975 as i64) as f64);
            return Some(if ((l.v586 as i64) != 0_i64) { 1716 } else { 1721 });
        }
        1716 => {
            l.v927 = (l.v20 as f64);
            l.v913 = (malloc(&[(l.v20.wrapping_shl((7_i64 as u32)))]) as u64);
            return Some(if ((l.v913 as i64) == 0_i64) { 1717 } else { 1720 });
        }
        1717 => {
            return Some(1718);
        }
        1718 => {
            let _ = sub_16c973(&[8_i64, (l.v586 as i64)]);
            return Some(1722);
        }
        1719 => {
            return Some(1720);
        }
        _ => None,
    }
}

// split-helper 44/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1720..1760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part43(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpackhi_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1720 => {
            return Some(1723);
        }
        1721 => {
            return Some(1722);
        }
        1722 => {
            l.v913 = (8_i64 as u64);
            l.v927 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1723);
        }
        1723 => {
            return Some(if (l.v20 == ((0.0_f64).to_bits() as i64)) { 1724 } else { 1729 });
        }
        1724 => {
            l.v363 = 0_i64;
            return Some(if ((l.v587 as i64) == ((0.0_f64).to_bits() as i64)) { 1725 } else { 1727 });
        }
        1725 => {
            return Some(1888);
        }
        1726 => {
            return Some(1727);
        }
        1727 => {
            return Some(1886);
        }
        1728 => {
            return Some(1729);
        }
        1729 => {
            let _ = (((l.v963 as i64).wrapping_add(0_i64)), ((l.v585 as i64).wrapping_add((8_i64.wrapping_mul(l.v20)))));
            l.v588 = ((l.v935 as i64) as f64);
            l.v589 = ((l.v936 as i64) as f64);
            let _ = ((l.n as i64), (0_i64.wrapping_add(1_i64)));
            l.v915 = (0_i64.wrapping_add(0_i64));
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
            l.v929 = ((0_i64.wrapping_add(2_i64)) as u64);
            let _ = ((l.v917.wrapping_add(0_i64)), 0_i64);
            l.v590 = (l.v585 as i64);
            l.v591 = ((l.v913 as i64) as u64);
            let _ = (((l.v970 as i64).wrapping_add(0_i64)), (l.v935 as i64));
            l.v925 = ((l.v936 as i64) as f64);
            return Some(1730);
        }
        1730 => {
            return Some(if (2_i64 != 0_i64) { 1731 } else { 1884 });
        }
        1731 => {
            l.v20 = l.v590;
            l.ptr = (l.v590.wrapping_add(1_i64));
            l.v592 = (sub_5891a0(&[(l.v588 as i64), (l.v589 as i64), l.v590]) as u64);
            l.v594 = (_mm_cvtsi32_si128(&[((l.v592 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v595 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v594 as i64), (l.v594 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(1732);
        }
        1732 => {
            return Some(if true { 1733 } else { 1742 });
        }
        1733 => {
            l.v597 = (((l.n as i64) & (l.v592 as i64)) as u64);
            l.v598 = l.v915;
            l.v599 = (_mm_loadu_si128(&[(l.v915.wrapping_add((l.v597 as i64)))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v599 as i64), (l.v595 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 1735 } else { 1737 });
        }
        1734 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(1732);
        }
        1735 => {
            return Some(1742);
        }
        1736 => {
            return Some(1737);
        }
        1737 => {
            return Some(1738);
        }
        1738 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v599 as i64), -1_i64])]) != 0_i64) { 1739 } else { 1741 });
        }
        1739 => {
            return Some(1753);
        }
        1740 => {
            return Some(1741);
        }
        1741 => {
            l.v592 = ((l.i.wrapping_add(((l.v597 as i64).wrapping_add(16_i64)))) as u64);
            return Some(1732);
        }
        1742 => {
            return Some(1743);
        }
        1743 => {
            return Some(if true { 1744 } else { 1751 });
        }
        1744 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, ((l.n as i64) & ((l.v597 as i64).wrapping_add(0_i64))));
            return Some(if (l.v20 == (l.v915.wrapping_sub(((160_i64.wrapping_mul(0_i64)).wrapping_sub(160_i64))))) { 1745 } else { 1747 });
        }
        1745 => {
            return Some(1751);
        }
        1746 => {
            return Some(1747);
        }
        1747 => {
            l.v601 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v601 = ((((((l.v601 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v601 as i64));
            return Some(if ((l.v601 as i64) == 0_i64) { 1748 } else { 1750 });
        }
        1748 => {
            return Some(1738);
        }
        1749 => {
            return Some(1750);
        }
        1750 => {
            return Some(1743);
        }
        1751 => {
            l.v602 = ((l.v915.wrapping_sub((160_i64.wrapping_mul(0_i64)))) as u64);
            l.v603 = ((-3689348814741910323_i64.wrapping_mul(((160_i64.wrapping_mul(0_i64)).wrapping_shr((5_i64 as u32))))) as u64);
            l.v604 = (((l.n as i64) & ((l.v603 as i64).wrapping_sub(16_i64))) as u64);
            let _ = _BitScanReverse(&[(l.v605 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(l.v915.wrapping_add((l.v604 as i64)))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[({ let _ = _mm_loadu_si128(&[(l.v915.wrapping_sub((3689348814741910323_i64.wrapping_mul(((160_i64.wrapping_mul(0_i64)).wrapping_shr((5_i64 as u32)))))))]); -1_i64 })])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v20 = (((((l.v20 as i64) >> 8) << 8) | (((if ((((l.v605 as i64) ^ 15_i64).wrapping_add(0_i64)) < 16_i64) { 1_i64 } else { 0_i64 }) as u8) as i64)));
            let _ = (((0_i64 as u8) as i64), ((l.v20.wrapping_neg()) | 128_i64));
            let _ = ((l.v915.wrapping_add((l.v603 as i64))), 0_i64);
            let _ = ((l.v598.wrapping_add(((l.v604 as i64).wrapping_add(16_i64)))), 0_i64);
            l.v608 = ((l.v602 as i64).wrapping_sub(152_i64));
            return Some(if (l.v608 == -1_i64) { 1752 } else { 1754 });
        }
        1752 => {
            return Some(1753);
        }
        1753 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1754);
        }
        1754 => {
            let _ = ((l.v959.wrapping_add(15_i64)), ((l.v602 as i64).wrapping_sub(32_i64)));
            let _ = ((l.v959.wrapping_add(13_i64)), ((l.v602 as i64).wrapping_sub(48_i64)));
            let _ = ((l.v959.wrapping_add(11_i64)), ((l.v602 as i64).wrapping_sub(64_i64)));
            let _ = ((l.v959.wrapping_add(9_i64)), ((l.v602 as i64).wrapping_sub(80_i64)));
            l.v609 = (((l.v602 as i64).wrapping_sub(144_i64)) as i128);
            l.v610 = (((l.v602 as i64).wrapping_sub(128_i64)) as i128);
            l.v611 = (((l.v602 as i64).wrapping_sub(112_i64)) as i128);
            let _ = ((l.v959.wrapping_add(7_i64)), ((l.v602 as i64).wrapping_sub(96_i64)));
            let _ = ((l.v959.wrapping_add(5_i64)), (l.v611 as i64));
            let _ = ((l.v959.wrapping_add(3_i64)), (l.v610 as i64));
            let _ = ((l.v959.wrapping_add(1_i64)), (l.v609 as i64));
            l.v362 = (((l.v602 as i64).wrapping_sub(8_i64)) as u64);
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v362 as i64));
            let _ = (0_i64, ((l.v602 as i64).wrapping_sub(24_i64)));
            let _ = ((l.v959.wrapping_add(0_i64)), l.v608);
            l.v974 = 0_i64;
            l.v612 = (_mm_sub_pd(&[(l.v959.wrapping_add(13_i64)), (l.v959.wrapping_add(10_i64))]) as i128);
            l.v613 = ((_mm_unpackhi_pd(&[(l.v612 as i64), (l.v612 as i64)]).wrapping_add(0_i64)) as f64);
            return Some(if ((l.v613 as i64) > ((l.v612 as i64).wrapping_add(0_i64))) { 1755 } else { 1756 });
        }
        1755 => {
            l.v974 = 1_i64;
            let _ = (((l.v612 as i64).wrapping_add(0_i64)), (l.v613 as i64));
            return Some(1756);
        }
        1756 => {
            return Some(if (((l.v959.wrapping_add(15_i64)).wrapping_sub((l.v959.wrapping_add(12_i64)))) > ((l.v612 as i64).wrapping_add(0_i64))) { 1757 } else { 1758 });
        }
        1757 => {
            l.v974 = 2_i64;
            return Some(1758);
        }
        1758 => {
            l.v967 = 0_i64;
            l.v968 = l.v974;
            let _ = ((((l.src.wrapping_add(0_i64)) as u8) as i64), l.v20);
            let _ = ((l.v921 as i64), (l.v362 as i64));
            return Some(if ((l.v362 as i64) < 9_i64) { 1759 } else { 1761 });
        }
        1759 => {
            l.v614 = 4_i64;
            let _ = ((l.v918.wrapping_add(0_i64)), 0_i64);
            l.v6 = (0_i64 as u64);
            return Some(1873);
        }
        _ => None,
    }
}

// split-helper 45/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1760..1800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part44(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let calloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_577600 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c2d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1760 => {
            return Some(1761);
        }
        1761 => {
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), ({ let _d = 9_i64; if _d == 0 { 0_i64 } else { (l.v362 as i64).wrapping_div(_d) } }));
            l.v586 = ((8_i64.wrapping_mul(({ let _d = 9_i64; if _d == 0 { 0_i64 } else { (l.v362 as i64).wrapping_div(_d) } }))) as u64);
            let _ = ((l.v918.wrapping_add(0_i64)), malloc(&[(l.v586 as i64)]));
            return Some(if ((l.v918.wrapping_add(0_i64)) == 0_i64) { 1762 } else { 1764 });
        }
        1762 => {
            return Some(1718);
        }
        1763 => {
            return Some(1764);
        }
        1764 => {
            l.v616 = (_mm_load_si128(&[0_i64]) as i128);
            l.v617 = (_mm_load_si128(&[0_i64]) as i128);
            l.v933 = ((l.v585 as i64) as f64);
            return Some(if ((l.v362 as i64) >= 36_i64) { 1765 } else { 1771 });
        }
        1765 => {
            l.v619 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v618 = (((l.v916 as i64).wrapping_add(0_i64)) & 144115188075855868_i64);
            l.v621 = (0_i64 as u64);
            l.v615 = (_mm_load_si128(&[0_i64]) as i128);
            l.v620 = (l.v918.wrapping_add(0_i64));
            return Some(1766);
        }
        1766 => {
            let _ = ((l.v620.wrapping_add(({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v621 as i64).wrapping_div(_d) } }))), (l.v615 as i64));
            let _ = ((l.v620.wrapping_add((({ let _d = 8_i64; if _d == 0 { 0_i64 } else { (l.v621 as i64).wrapping_div(_d) } }).wrapping_add(2_i64)))), _mm_add_epi64(&[(l.v615 as i64), (l.v616 as i64)]));
            l.v615 = (_mm_add_epi64(&[(l.v615 as i64), (l.v617 as i64)]) as i128);
            l.v621 = ((l.v621 as i64).wrapping_add(32_i64) as u64);
            return Some(if ((((-2049638230412172401_i64.wrapping_mul((l.v362 as i64))).wrapping_shr((64_i64 as u32))) & -32_i64) != (l.v621 as i64)) { 1766 } else { 1767 });
        }
        1767 => {
            return Some(if (l.v619 != l.v618) { 1768 } else { 1770 });
        }
        1768 => {
            return Some(1773);
        }
        1769 => {
            return Some(1770);
        }
        1770 => {
            l.v956 = l.v967;
            l.v953 = l.v956;
            return Some(1778);
        }
        1771 => {
            l.v618 = 0_i64;
            l.v619 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v620 = (l.v918.wrapping_add(0_i64));
            return Some(1772);
        }
        1772 => {
            return Some(1773);
        }
        1773 => {
            let _ = ((l.v620.wrapping_add(l.v618)), l.v618);
            l.v618 = (l.v618 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v619 != l.v618) { 1772 } else { 1774 });
        }
        1774 => {
            l.v956 = l.v967;
            l.v953 = l.v956;
            return Some(if ((l.v362 as i64) <= 17_i64) { 1775 } else { 1777 });
        }
        1775 => {
            l.v6 = (9_i64 as u64);
            l.v623 = (36_i64 as u64);
            return Some(1782);
        }
        1776 => {
            return Some(1777);
        }
        1777 => {
            return Some(1778);
        }
        1778 => {
            l.v622 = l.v619;
            return Some(if ((l.v362 as i64) >= 189_i64) { 1779 } else { 1780 });
        }
        1779 => {
            let _ = sub_577600(&[l.v620, l.v619, l.v953, (l.v615 as i64)]);
            return Some(1781);
        }
        1780 => {
            let _ = sub_57c2d0(&[l.v620, l.v619, l.v956]);
            return Some(1781);
        }
        1781 => {
            l.v6 = ((9_i64.wrapping_mul(l.v622)) as u64);
            l.v623 = ((36_i64.wrapping_mul(l.v622)) as u64);
            return Some(1782);
        }
        1782 => {
            l.v932 = ((l.v587 as i64) as f64);
            l.v624 = calloc(&[(l.v623 as i64), 1_i64]);
            return Some(if (l.v624 == 0_i64) { 1783 } else { 1785 });
        }
        1783 => {
            let _ = sub_16c973(&[4_i64, (l.v623 as i64)]);
            return Some(1784);
        }
        1784 => {
            let _ = sub_172658(&[(l.v559 as i64), 0_i64, 0_i64]);
            return Some(1785);
        }
        1785 => {
            l.v614 = l.v624;
            l.v626 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v625 = (0_i64.wrapping_add(1_i64));
            l.v627 = 0_i64;
            l.v628 = (0_i64 as u64);
            l.v629 = (l.v918.wrapping_add(0_i64));
            return Some(1786);
        }
        1786 => {
            l.v630 = (l.v629.wrapping_add(l.v627));
            l.v631 = (9_i64.wrapping_mul(l.v630));
            return Some(if ((9_i64.wrapping_mul(l.v630)) >= (l.v626 as i64)) { 1787 } else { 1789 });
        }
        1787 => {
            return Some(19);
        }
        1788 => {
            return Some(1789);
        }
        1789 => {
            return Some(if ((l.v628 as i64) >= (l.v6 as i64)) { 1790 } else { 1792 });
        }
        1790 => {
            return Some(1839);
        }
        1791 => {
            return Some(1792);
        }
        1792 => {
            l.v632 = ((l.v625.wrapping_add((72_i64.wrapping_mul(l.v630)))) as f32);
            let _ = ((l.v614.wrapping_add((4_i64.wrapping_mul((l.v628 as i64))))), (l.v632 as i64));
            l.v633 = (l.v631.wrapping_add(1_i64));
            return Some(if ((l.v631.wrapping_add(1_i64)) >= (l.v626 as i64)) { 1793 } else { 1795 });
        }
        1793 => {
            return Some(20);
        }
        1794 => {
            return Some(1795);
        }
        1795 => {
            l.v634 = (((l.v628 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(1_i64)) >= (l.v6 as i64)) { 1796 } else { 1798 });
        }
        1796 => {
            return Some(1840);
        }
        1797 => {
            return Some(1798);
        }
        1798 => {
            l.v635 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(8_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(4_i64)))), (l.v635 as i64));
            l.v633 = (l.v631.wrapping_add(2_i64));
            return Some(if ((l.v631.wrapping_add(2_i64)) >= (l.v626 as i64)) { 1799 } else { 1801 });
        }
        1799 => {
            return Some(20);
        }
        _ => None,
    }
}

// split-helper 46/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1800..1840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part45(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    match pc {
        1800 => {
            return Some(1801);
        }
        1801 => {
            l.v634 = (((l.v628 as i64).wrapping_add(2_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(2_i64)) >= (l.v6 as i64)) { 1802 } else { 1804 });
        }
        1802 => {
            return Some(1840);
        }
        1803 => {
            return Some(1804);
        }
        1804 => {
            l.v636 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(16_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(8_i64)))), (l.v636 as i64));
            l.v633 = (l.v631.wrapping_add(3_i64));
            return Some(if ((l.v631.wrapping_add(3_i64)) >= (l.v626 as i64)) { 1805 } else { 1807 });
        }
        1805 => {
            return Some(20);
        }
        1806 => {
            return Some(1807);
        }
        1807 => {
            l.v634 = (((l.v628 as i64).wrapping_add(3_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(3_i64)) >= (l.v6 as i64)) { 1808 } else { 1810 });
        }
        1808 => {
            return Some(1840);
        }
        1809 => {
            return Some(1810);
        }
        1810 => {
            l.v637 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(24_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(12_i64)))), (l.v637 as i64));
            l.v633 = (l.v631.wrapping_add(4_i64));
            return Some(if ((l.v631.wrapping_add(4_i64)) >= (l.v626 as i64)) { 1811 } else { 1813 });
        }
        1811 => {
            return Some(20);
        }
        1812 => {
            return Some(1813);
        }
        1813 => {
            l.v634 = (((l.v628 as i64).wrapping_add(4_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(4_i64)) >= (l.v6 as i64)) { 1814 } else { 1816 });
        }
        1814 => {
            return Some(1840);
        }
        1815 => {
            return Some(1816);
        }
        1816 => {
            l.v638 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(32_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(16_i64)))), (l.v638 as i64));
            l.v633 = (l.v631.wrapping_add(5_i64));
            return Some(if ((l.v631.wrapping_add(5_i64)) >= (l.v626 as i64)) { 1817 } else { 1819 });
        }
        1817 => {
            return Some(20);
        }
        1818 => {
            return Some(1819);
        }
        1819 => {
            l.v634 = (((l.v628 as i64).wrapping_add(5_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(5_i64)) >= (l.v6 as i64)) { 1820 } else { 1822 });
        }
        1820 => {
            return Some(1840);
        }
        1821 => {
            return Some(1822);
        }
        1822 => {
            l.v639 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(40_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(20_i64)))), (l.v639 as i64));
            l.v633 = (l.v631.wrapping_add(6_i64));
            return Some(if ((l.v631.wrapping_add(6_i64)) >= (l.v626 as i64)) { 1823 } else { 1825 });
        }
        1823 => {
            return Some(20);
        }
        1824 => {
            return Some(1825);
        }
        1825 => {
            l.v634 = (((l.v628 as i64).wrapping_add(6_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(6_i64)) >= (l.v6 as i64)) { 1826 } else { 1828 });
        }
        1826 => {
            return Some(1840);
        }
        1827 => {
            return Some(1828);
        }
        1828 => {
            l.v640 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(48_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(24_i64)))), (l.v640 as i64));
            l.v633 = (l.v631.wrapping_add(7_i64));
            return Some(if ((l.v631.wrapping_add(7_i64)) >= (l.v626 as i64)) { 1829 } else { 1831 });
        }
        1829 => {
            return Some(20);
        }
        1830 => {
            return Some(1831);
        }
        1831 => {
            l.v634 = (((l.v628 as i64).wrapping_add(7_i64)) as u64);
            return Some(if (((l.v628 as i64).wrapping_add(7_i64)) >= (l.v6 as i64)) { 1832 } else { 1834 });
        }
        1832 => {
            return Some(1840);
        }
        1833 => {
            return Some(1834);
        }
        1834 => {
            l.v641 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(56_i64)))) as f32);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(28_i64)))), (l.v641 as i64));
            l.v633 = (l.v631.wrapping_add(8_i64));
            return Some(if ((l.v631.wrapping_add(8_i64)) >= (l.v626 as i64)) { 1835 } else { 1837 });
        }
        1835 => {
            return Some(20);
        }
        1836 => {
            return Some(1837);
        }
        1837 => {
            return Some(if (((9_i64.wrapping_mul(({ let _d = 9_i64; if _d == 0 { 0_i64 } else { (l.v6 as i64).wrapping_div(_d) } }))).wrapping_add(9_i64)) == ((l.v628 as i64).wrapping_add(9_i64))) { 1838 } else { 1841 });
        }
        1838 => {
            l.v628 = ((l.v628 as i64).wrapping_add(8_i64) as u64);
            return Some(1839);
        }
        1839 => {
            l.v634 = ((l.v628 as i64) as u64);
            return Some(1840);
        }
        _ => None,
    }
}

// split-helper 47/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1840..1880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part46(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_cvtps_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_max_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_min_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let fmax = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).max(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let fmin = |_a: &[i64]| -> i64 { if let (Some(&x), Some(&y)) = (_a.first(), _a.get(1)) { f64::from_bits(x as u64).min(f64::from_bits(y as u64)).to_bits() as i64 } else { 0_i64 } };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_181980 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1840 => {
            let _ = sub_172658(&[(l.v634 as i64), (l.v6 as i64), 0_i64]);
            return Some(1841);
        }
        1841 => {
            l.v642 = ((l.v625.wrapping_add(((8_i64.wrapping_mul(l.v631)).wrapping_add(64_i64)))) as f32);
            l.v627 = (l.v627 as i64).wrapping_add(8_i64);
            let _ = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v628 as i64))).wrapping_add(32_i64)))), (l.v642 as i64));
            l.v628 = ((l.v628 as i64).wrapping_add(9_i64) as u64);
            return Some(if ((l.v586 as i64) != l.v627) { 1786 } else { 1842 });
        }
        1842 => {
            l.v643 = 1_i64;
            l.v644 = (0_i64 as u64);
            l.v645 = (((l.v916 as i64).wrapping_add(0_i64)) as u64);
            return Some(1843);
        }
        1843 => {
            return Some(if (2_i64 != 0_i64) { 1844 } else { 1872 });
        }
        1844 => {
            l.v662 = (((l.v644 as i64).wrapping_add(48_i64)) as u64);
            l.v648 = (((l.v644 as i64).wrapping_add(48_i64)) as u64);
            return Some(if ((l.v645 as i64) < ((l.v644 as i64).wrapping_add(48_i64))) { 1845 } else { 1846 });
        }
        1845 => {
            l.v648 = ((l.v645 as i64) as u64);
            return Some(1846);
        }
        1846 => {
            l.v649 = ((9_i64.wrapping_mul((l.v648 as i64))) as u64);
            l.v661 = ((0_i64.wrapping_neg()) as f64);
            l.v660 = (0_i64 as f64);
            l.v650 = (0_i64 as i128);
            l.v659 = (0_i64 as i128);
            return Some(if ((l.v645 as i64) > (l.v644 as i64)) { 1847 } else { 1864 });
        }
        1847 => {
            l.v651 = (l.v643 as u64);
            l.v652 = ((0_i64.wrapping_neg()) as f64);
            l.v653 = (0_i64 as f64);
            l.v654 = (0_i64 as i128);
            l.v655 = (0_i64 as i128);
            return Some(1848);
        }
        1848 => {
            return Some(if true { 1849 } else { 1862 });
        }
        1849 => {
            l.v656 = (((l.v651 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if (((l.v651 as i64).wrapping_sub(1_i64)) >= (l.v6 as i64)) { 1850 } else { 1852 });
        }
        1850 => {
            return Some(1862);
        }
        1851 => {
            return Some(1852);
        }
        1852 => {
            return Some(if ((l.v651 as i64) >= (l.v6 as i64)) { 1853 } else { 1855 });
        }
        1853 => {
            return Some(3);
        }
        1854 => {
            return Some(1855);
        }
        1855 => {
            l.v656 = (((l.v651 as i64).wrapping_add(1_i64)) as u64);
            return Some(if (((l.v651 as i64).wrapping_add(1_i64)) >= (l.v6 as i64)) { 1856 } else { 1858 });
        }
        1856 => {
            return Some(1862);
        }
        1857 => {
            return Some(1858);
        }
        1858 => {
            l.v657 = ((l.v614.wrapping_add(((4_i64.wrapping_mul((l.v651 as i64))).wrapping_sub(4_i64)))) as f64);
            l.v660 = (fmin(&[(l.v657 as i64), (l.v653 as i64)]) as f64);
            l.v658 = (_mm_cvtps_pd(&[(l.v614.wrapping_add((4_i64.wrapping_mul((l.v651 as i64)))))]) as i128);
            l.v661 = (fmax(&[(l.v657 as i64), (l.v652 as i64)]) as f64);
            l.v650 = (_mm_min_pd(&[(l.v658 as i64), (l.v654 as i64)]) as i128);
            l.v659 = (_mm_max_pd(&[(l.v658 as i64), (l.v655 as i64)]) as i128);
            l.v652 = ((l.v661 as i64) as f64);
            l.v653 = ((l.v660 as i64) as f64);
            l.v654 = ((l.v650 as i64) as i128);
            l.v655 = ((l.v659 as i64) as i128);
            l.v67 = ((if (((l.v651 as i64).wrapping_add(2_i64)) < (l.v649 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v651 = ((l.v651 as i64).wrapping_add(3_i64) as u64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1859 } else { 1861 });
        }
        1859 => {
            return Some(1865);
        }
        1860 => {
            return Some(1861);
        }
        1861 => {
            return Some(1848);
        }
        1862 => {
            return Some(1863);
        }
        1863 => {
            let _ = sub_172658(&[(l.v656 as i64), (l.v6 as i64), 0_i64]);
            return Some(1864);
        }
        1864 => {
            return Some(1865);
        }
        1865 => {
            l.v646 = (l.v959.wrapping_add(8_i64));
            return Some(if ((l.v959.wrapping_add(8_i64)) == (l.v959.wrapping_add(6_i64))) { 1866 } else { 1867 });
        }
        1866 => {
            let _ = ((l.v920 as i64), (l.v661 as i64));
            let _ = ((l.v923 as i64), (l.v660 as i64));
            l.v939 = ((l.v659 as i64) as i128);
            let _ = (l.dest, (l.v650 as i64));
            let _ = sub_181980(&[(l.v959.wrapping_add(6_i64)), (l.v645 as i64), (l.v628 as i64)]);
            l.v659 = ((l.v939 as i64) as i128);
            l.v660 = ((l.v923 as i64) as f64);
            l.v661 = ((l.v920 as i64) as f64);
            l.v662 = (((l.v644 as i64).wrapping_add(48_i64)) as u64);
            l.v645 = (((l.v916 as i64).wrapping_add(0_i64)) as u64);
            return Some(1867);
        }
        1867 => {
            l.v647 = (l.v959.wrapping_add(7_i64));
            l.v628 = ((l.v646.wrapping_shl((6_i64 as u32))) as u64);
            let _ = (((l.v959.wrapping_add(7_i64)).wrapping_add((l.v628 as i64))), (9_i64.wrapping_mul((l.v644 as i64))));
            let _ = ((l.v647.wrapping_add(((l.v628 as i64).wrapping_add(8_i64)))), (l.v649 as i64));
            let _ = ((l.v647.wrapping_add(((l.v628 as i64).wrapping_add(16_i64)))), (l.v660 as i64));
            let _ = ((l.v647.wrapping_add(((l.v628 as i64).wrapping_add(24_i64)))), (l.v650 as i64));
            let _ = ((l.v647.wrapping_add(((l.v628 as i64).wrapping_add(40_i64)))), (l.v661 as i64));
            let _ = ((l.v647.wrapping_add(((l.v628 as i64).wrapping_add(48_i64)))), (l.v659 as i64));
            let _ = ((l.v959.wrapping_add(8_i64)), (l.v646.wrapping_add(1_i64)));
            l.v643 = (l.v643 as i64).wrapping_add(432_i64);
            l.v644 = ((l.v662 as i64) as u64);
            return Some(if ((l.v662 as i64) < (l.v645 as i64)) { 1868 } else { 1870 });
        }
        1868 => {
            return Some(1843);
        }
        1869 => {
            return Some(1870);
        }
        1870 => {
            return Some(1872);
        }
        1871 => {
            return Some(1843);
        }
        1872 => {
            l.v591 = ((l.v913 as i64) as u64);
            l.v585 = ((l.v933 as i64) as f64);
            l.v587 = ((l.v932 as i64) as f64);
            return Some(1873);
        }
        1873 => {
            return Some(if ((l.v959.wrapping_add(3_i64)) != 0_i64) { 1874 } else { 1875 });
        }
        1874 => {
            let _ = free(&[(l.v959.wrapping_add(4_i64))]);
            return Some(1875);
        }
        1875 => {
            let _ = ((l.v959.wrapping_add(3_i64)), (l.v6 as i64));
            let _ = ((l.v959.wrapping_add(4_i64)), l.v614);
            let _ = ((l.v959.wrapping_add(5_i64)), (l.v6 as i64));
            return Some(if ((l.v921 as i64) >= 9_i64) { 1876 } else { 1877 });
        }
        1876 => {
            let _ = free(&[(l.v918.wrapping_add(0_i64))]);
            return Some(1877);
        }
        1877 => {
            l.v362 = (((l.v950 as i64).wrapping_add(0_i64)) as u64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != 0_i64) { 1878 } else { 1879 });
        }
        1878 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(1879);
        }
        1879 => {
            l.v929 = ((l.v929 as i64).wrapping_add((((l.src.wrapping_add(0_i64)) as u8) as i64)) as u64);
            let _ = ((((l.v938 as i64).wrapping_add(0_i64)).wrapping_neg()).wrapping_neg());
            l.v663 = ((l.v917.wrapping_add(0_i64)).wrapping_shl((7_i64 as u32)));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(112_i64)))), (l.v959.wrapping_add(14_i64)));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(96_i64)))), (l.v959.wrapping_add(12_i64)));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(80_i64)))), (l.v959.wrapping_add(10_i64)));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(64_i64)))), (l.v959.wrapping_add(8_i64)));
            l.v664 = (_mm_loadu_si128(&[l.v959]) as i128);
            l.v665 = ((l.v959.wrapping_add(2_i64)) as i128);
            l.v666 = ((l.v959.wrapping_add(4_i64)) as i128);
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(48_i64)))), (l.v959.wrapping_add(6_i64)));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(32_i64)))), (l.v666 as i64));
            let _ = (((l.v591 as i64).wrapping_add((l.v663.wrapping_add(16_i64)))), (l.v665 as i64));
            let _ = (((l.v591 as i64).wrapping_add(l.v663)), (l.v664 as i64));
            let _ = (0_i64.wrapping_add(0_i64));
            l.v590 = l.ptr;
            l.v588 = (((l.v970 as i64).wrapping_add(0_i64)) as f64);
            l.v589 = ((l.v925 as i64) as f64);
            return Some(if (l.ptr != ((l.v963 as i64).wrapping_add(0_i64))) { 1880 } else { 1882 });
        }
        _ => None,
    }
}

// split-helper 48/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1880..1920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part47(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1880 => {
            return Some(1730);
        }
        1881 => {
            return Some(1882);
        }
        1882 => {
            return Some(1884);
        }
        1883 => {
            return Some(1730);
        }
        1884 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v929 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v938 as i64).wrapping_add(0_i64)));
            l.v363 = (l.v917.wrapping_add(0_i64));
            return Some(if ((l.v587 as i64) != ((0.0_f64).to_bits() as i64)) { 1885 } else { 1887 });
        }
        1885 => {
            return Some(1886);
        }
        1886 => {
            let _ = free(&[(l.v585 as i64)]);
            return Some(1887);
        }
        1887 => {
            return Some(1888);
        }
        1888 => {
            let _ = sub_57c6a0(&[l.v987]);
            l.v667 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.v917.wrapping_add(0_i64)), l.v363);
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 1889 } else { 1908 });
        }
        1889 => {
            l.v668 = (0_i64.wrapping_add(3_i64));
            return Some(if ((0_i64.wrapping_add(3_i64)) != 0_i64) { 1890 } else { 1905 });
        }
        1890 => {
            l.v669 = (0_i64.wrapping_add(0_i64));
            l.v670 = ((0_i64.wrapping_add(0_i64)).wrapping_add(16_i64));
            let _ = (0_i64, (!_mm_movemask_epi8(&[_mm_load_si128(&[(0_i64.wrapping_add(0_i64))])])));
            return Some(1891);
        }
        1891 => {
            return Some(1892);
        }
        1892 => {
            return Some(if (0_i64 == 0_i64) { 1893 } else { 1895 });
        }
        1893 => {
            l.v672 = (_mm_load_si128(&[l.v670]) as i128);
            l.v669 = (l.v669 as i64).wrapping_sub(2560_i64);
            l.v670 = (l.v670 as i64).wrapping_add(1_i64) as i64;
            let _ = (0_i64, _mm_movemask_epi8(&[(l.v672 as i64)]));
            return Some(1892);
        }
        1894 => {
            let _ = (((0_i64 as u16) as i64), (!0_i64));
            return Some(1892);
        }
        1895 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v673 = (l.v669.wrapping_sub((160_i64.wrapping_mul(0_i64))));
            return Some(if ((l.v673.wrapping_sub(152_i64)) != 0_i64) { 1896 } else { 1897 });
        }
        1896 => {
            let _ = free(&[(l.v673.wrapping_sub(144_i64))]);
            return Some(1897);
        }
        1897 => {
            return Some(if ((l.v673.wrapping_sub(128_i64)) != 0_i64) { 1898 } else { 1899 });
        }
        1898 => {
            let _ = free(&[(l.v673.wrapping_sub(120_i64))]);
            return Some(1899);
        }
        1899 => {
            return Some(if ((l.v673.wrapping_sub(104_i64)) != 0_i64) { 1900 } else { 1901 });
        }
        1900 => {
            let _ = free(&[(l.v673.wrapping_sub(96_i64))]);
            return Some(1901);
        }
        1901 => {
            return Some(if ((l.v673.wrapping_sub(24_i64)) != 0_i64) { 1902 } else { 1903 });
        }
        1902 => {
            let _ = free(&[(l.v673.wrapping_sub(16_i64))]);
            return Some(1903);
        }
        1903 => {
            let _ = (0_i64, (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            l.v668 = (l.v668 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v668 != 0_i64) { 1891 } else { 1904 });
        }
        1904 => {
            return Some(1905);
        }
        1905 => {
            l.v362 = (((l.v950 as i64).wrapping_add(0_i64)) as u64);
            l.v363 = (l.v917.wrapping_add(0_i64));
            return Some(if ((161_i64.wrapping_mul(l.v667)) != -177_i64) { 1906 } else { 1907 });
        }
        1906 => {
            let _ = free(&[((0_i64.wrapping_add(0_i64)).wrapping_sub(((160_i64.wrapping_mul(l.v667)).wrapping_sub(160_i64))))]);
            return Some(1907);
        }
        1907 => {
            return Some(1908);
        }
        1908 => {
            return Some(if (((((l.v978 as i64).wrapping_add(0_i64)) as u8) as i64) == 0_i64) { 1909 } else { 1911 });
        }
        1909 => {
            let _ = (0_i64, -1_i64);
            l.v359 = l.v922;
            l.v360 = (l.v913 as i64);
            l.v361 = ((l.v927 as i64) as f64);
            return Some(2126);
        }
        1910 => {
            return Some(1911);
        }
        1911 => {
            l.v359 = l.v922;
            l.v360 = (l.v913 as i64);
            l.v361 = ((l.v927 as i64) as f64);
            return Some(if (l.v924 == -1_i64) { 1912 } else { 1914 });
        }
        1912 => {
            l.v345 = (0_i64 as u64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            return Some(641);
        }
        1913 => {
            return Some(1914);
        }
        1914 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(1_i64)), 8_i64);
            l.v674 = ((l.v947 as i64) as i8);
            return Some(if ((l.v947 as i64) != 5_i64) { 1915 } else { 1918 });
        }
        1915 => {
            l.v685 = 0_i64;
            return Some(1916);
        }
        1916 => {
            l.v687 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(1945);
        }
        1917 => {
            return Some(1918);
        }
        1918 => {
            l.v675 = (l.v948 as i64);
            return Some(if ((l.v948 as i64) == 0_i64) { 1919 } else { 1921 });
        }
        1919 => {
            l.v685 = 0_i64;
            l.v359 = l.v922;
            return Some(1916);
        }
        _ => None,
    }
}

// split-helper 49/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1920..1960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part48(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1920 => {
            return Some(1921);
        }
        1921 => {
            l.v915 = (((((l.v915 as i64) >> 8) << 8) | ((5_i64 as u8) as i64)));
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), ((l.v948 as i64).wrapping_add(1_i64)));
            return Some(1922);
        }
        1922 => {
            return Some(if (2_i64 != 0_i64) { 1923 } else { 1943 });
        }
        1923 => {
            l.v676 = (l.v675.wrapping_add(180_i64));
            l.ptr = l.v675;
            let _ = ((l.v918.wrapping_add(0_i64)), (l.v675.wrapping_add(313_i64)));
            l.v677 = (3_i64.wrapping_mul((8_i64.wrapping_mul((((l.v918.wrapping_add(0_i64)) as u32) as i64)))));
            l.v678 = -1_i64;
            return Some(1924);
        }
        1924 => {
            return Some(if (l.v677 == 0_i64) { 1925 } else { 1927 });
        }
        1925 => {
            l.v678 = (l.v918.wrapping_add(0_i64));
            return Some(1938);
        }
        1926 => {
            return Some(1927);
        }
        1927 => {
            l.v679 = (l.v676.wrapping_add(12_i64));
            l.v680 = ((l.v676.wrapping_add(2_i64)) as u64);
            l.v681 = (((l.v680 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v680 as i64) >= 5_i64) { 1928 } else { 1929 });
        }
        1928 => {
            l.v680 = (5_i64 as u64);
            return Some(1929);
        }
        1929 => {
            l.v682 = ((l.v681 as i64).wrapping_neg());
            l.v683 = (memcmp(&[0_i64, (l.v676.wrapping_add(1_i64)), (l.v680 as i64)]) as i32);
            return Some(if ((l.v683 as i64) != 0_i64) { 1930 } else { 1931 });
        }
        1930 => {
            l.v682 = (l.v683 as i64);
            return Some(1931);
        }
        1931 => {
            l.v684 = (((if (l.v682 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v682 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v678 = (l.v678 as i64).wrapping_add(1_i64) as i64;
            l.v677 = (l.v677 as i64).wrapping_sub(24_i64);
            l.v676 = l.v679;
            return Some(if ((l.v684 as i64) == 1_i64) { 1924 } else { 1932 });
        }
        1932 => {
            return Some(if ((l.v684 as i64) == 0_i64) { 1933 } else { 1937 });
        }
        1933 => {
            l.v686 = (32_i64.wrapping_mul(l.v678));
            l.v685 = 0_i64;
            return Some(if ((l.ptr.wrapping_add(l.v686)) == 4_i64) { 1934 } else { 1935 });
        }
        1934 => {
            l.v685 = (l.ptr.wrapping_add((l.v686.wrapping_add(8_i64))));
            return Some(1935);
        }
        1935 => {
            l.v359 = l.v922;
            l.v687 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(1944);
        }
        1936 => {
            return Some(1937);
        }
        1937 => {
            return Some(1938);
        }
        1938 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1939 } else { 1941 });
        }
        1939 => {
            l.v675 = (l.ptr.wrapping_add((l.v678.wrapping_add(79_i64))));
            return Some(1922);
        }
        1940 => {
            return Some(1941);
        }
        1941 => {
            return Some(1943);
        }
        1942 => {
            return Some(1922);
        }
        1943 => {
            l.v359 = l.v922;
            l.v687 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            l.v685 = 0_i64;
            return Some(1944);
        }
        1944 => {
            l.v674 = (l.v915 as i8);
            return Some(1945);
        }
        1945 => {
            l.v139 = ((if ((l.v687 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v688 = (9_i64.wrapping_mul((l.v687 as i64)));
            l.v689 = 180000_i64;
            return Some(if (!((l.v139 as i64) != 0_i64)) { 1946 } else { 1947 });
        }
        1946 => {
            l.v689 = l.v688;
            return Some(1947);
        }
        1947 => {
            let _ = (((l.v939 as i64).wrapping_add(0_i64)), l.v689);
            let _ = ((l.v923 as i64), (l.v946.wrapping_add(0_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v920 as i64), 0_i64);
            l.v690 = 0_i64;
            l.v691 = 0_i64;
            return Some(1948);
        }
        1948 => {
            let _ = (((l.v978 as i64).wrapping_add(0_i64)), ((l.v948 as i64).wrapping_add(1_i64)));
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), (l.v948 as i64));
            l.v921 = ((((((l.v921 as i64) >> 8) << 8) | (((if (((l.v674 as i64) != 5_i64) || ((l.v948 as i64) == 0_i64)) { 1_i64 } else { 0_i64 }) as u8) as i64))) as u128);
            return Some(1949);
        }
        1949 => {
            return Some(if (2_i64 != 0_i64) { 1950 } else { 2120 });
        }
        1950 => {
            l.v692 = (l.v690 as u64);
            return Some(if ((l.v691 != 0_i64) && (l.v691 != l.v689)) { 1951 } else { 2118 });
        }
        1951 => {
            l.v693 = l.v691;
            return Some(1952);
        }
        1952 => {
            l.v691 = (l.v693.wrapping_add(32_i64));
            l.v690 = (l.v690 as i64).wrapping_add(1_i64) as i64;
            return Some(if (l.v693 != 5_i64) { 1953 } else { 1955 });
        }
        1953 => {
            return Some(1949);
        }
        1954 => {
            return Some(1955);
        }
        1955 => {
            l.v695 = (l.v693.wrapping_add(8_i64));
            return Some(if (l.v695 == 0_i64) { 1956 } else { 1958 });
        }
        1956 => {
            return Some(1949);
        }
        1957 => {
            return Some(1958);
        }
        1958 => {
            let _ = ((l.n as i64), (l.v692 as i64));
            let _ = ((l.src.wrapping_add(0_i64)), ((l.v692 as i64).wrapping_add(1_i64)));
            l.v915 = (l.v693.wrapping_add(32_i64));
            let _ = (((l.v916 as i64).wrapping_add(0_i64)), l.v689);
            let _ = ((l.v918.wrapping_add(0_i64)), l.v685);
            l.v696 = (l.v693.wrapping_add(16_i64));
            return Some(1959);
        }
        1959 => {
            l.v697 = (l.v695.wrapping_add(360_i64));
            l.ptr = (l.v695.wrapping_add(626_i64));
            l.v698 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ptr))));
            l.v699 = -1_i64;
            return Some(1960);
        }
        _ => None,
    }
}

// split-helper 50/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=1960..2000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part49(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57b2b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1960 => {
            return Some(if (l.v698 == 0_i64) { 1961 } else { 1967 });
        }
        1961 => {
            l.v699 = l.ptr;
            return Some(1962);
        }
        1962 => {
            l.v359 = l.v922;
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 1963 } else { 1965 });
        }
        1963 => {
            l.v695 = (l.v695.wrapping_add(((8_i64.wrapping_mul(l.v699)).wrapping_add(632_i64))));
            return Some(1959);
        }
        1964 => {
            return Some(1965);
        }
        1965 => {
            return Some(2113);
        }
        1966 => {
            return Some(1967);
        }
        1967 => {
            l.v700 = (l.v697.wrapping_add(24_i64));
            l.v701 = ((l.v697.wrapping_add(16_i64)) as u64);
            l.v702 = (((l.v701 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v701 as i64) >= 4_i64) { 1968 } else { 1969 });
        }
        1968 => {
            l.v701 = (4_i64 as u64);
            return Some(1969);
        }
        1969 => {
            l.v703 = ((l.v702 as i64).wrapping_neg());
            l.v704 = (memcmp(&[("meshmiss_".as_ptr() as i64), (l.v697.wrapping_add(8_i64)), (l.v701 as i64)]) as i32);
            return Some(if ((l.v704 as i64) != 0_i64) { 1970 } else { 1971 });
        }
        1970 => {
            l.v703 = (l.v704 as i64);
            return Some(1971);
        }
        1971 => {
            l.v705 = (((if (l.v703 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v703 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v699 = (l.v699 as i64).wrapping_add(1_i64) as i64;
            l.v698 = (l.v698 as i64).wrapping_sub(24_i64);
            l.v697 = l.v700;
            return Some(if ((l.v705 as i64) == 1_i64) { 1960 } else { 1972 });
        }
        1972 => {
            return Some(if ((l.v705 as i64) != 0_i64) { 1973 } else { 1975 });
        }
        1973 => {
            return Some(1962);
        }
        1974 => {
            return Some(1975);
        }
        1975 => {
            l.v706 = (32_i64.wrapping_mul(l.v699));
            l.v359 = l.v922;
            l.v685 = (l.v918.wrapping_add(0_i64));
            l.v689 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v691 = l.v915;
            l.v690 = ((l.n as i64).wrapping_add(1_i64));
            return Some(if ((l.v695.wrapping_add(l.v706)) == 2_i64) { 1976 } else { 2116 });
        }
        1976 => {
            l.v707 = (l.v706.wrapping_add(l.v695));
            return Some(if (((l.v707.wrapping_add(8_i64)) == 0_i64) && ((l.v921 as i64) == 0_i64)) { 1977 } else { 2115 });
        }
        1977 => {
            let _ = (((l.v938 as i64).wrapping_add(0_i64)), (l.v707.wrapping_add(16_i64)));
            l.v708 = (((l.v978 as i64).wrapping_add(0_i64)) as f64);
            l.v709 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(1978);
        }
        1978 => {
            l.v710 = ((l.v709 as i64).wrapping_add(360_i64));
            l.ptr = ((l.v709 as i64).wrapping_add(626_i64));
            l.v711 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ptr))));
            l.v712 = -1_i64;
            return Some(1979);
        }
        1979 => {
            return Some(if (l.v711 == 0_i64) { 1980 } else { 1982 });
        }
        1980 => {
            l.v712 = l.ptr;
            return Some(2109);
        }
        1981 => {
            return Some(1982);
        }
        1982 => {
            l.v713 = (l.v710.wrapping_add(24_i64));
            l.v714 = ((l.v710.wrapping_add(16_i64)) as u64);
            l.v715 = (((l.v714 as i64).wrapping_sub(6_i64)) as u64);
            return Some(if ((l.v714 as i64) >= 6_i64) { 1983 } else { 1984 });
        }
        1983 => {
            l.v714 = (6_i64 as u64);
            return Some(1984);
        }
        1984 => {
            l.v716 = ((l.v715 as i64).wrapping_neg());
            l.v717 = (memcmp(&[0_i64, (l.v710.wrapping_add(8_i64)), (l.v714 as i64)]) as i32);
            return Some(if ((l.v717 as i64) != 0_i64) { 1985 } else { 1986 });
        }
        1985 => {
            l.v716 = (l.v717 as i64);
            return Some(1986);
        }
        1986 => {
            l.v718 = (((if (l.v716 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v716 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v712 = (l.v712 as i64).wrapping_add(1_i64) as i64;
            l.v711 = (l.v711 as i64).wrapping_sub(24_i64);
            l.v710 = l.v713;
            return Some(if ((l.v718 as i64) == 1_i64) { 1979 } else { 1987 });
        }
        1987 => {
            return Some(if ((l.v718 as i64) == 0_i64) { 1988 } else { 2108 });
        }
        1988 => {
            l.v719 = (32_i64.wrapping_mul(l.v712));
            l.v359 = l.v922;
            l.v685 = (l.v918.wrapping_add(0_i64));
            l.v689 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v691 = l.v915;
            l.v690 = ((l.n as i64).wrapping_add(1_i64));
            return Some(if ((((l.v709 as i64).wrapping_add(l.v719)) == 4_i64) && (((l.v938 as i64).wrapping_add(0_i64)) < (l.v719.wrapping_add(((l.v709 as i64).wrapping_add(24_i64)))))) { 1989 } else { 2106 });
        }
        1989 => {
            let _ = sub_57b2b0(&[l.v959, (l.v930 as i64), (l.v962 as i64), (l.n as i64)]);
            l.v720 = sub_177ccd0(&[0_i64, 10_i64]);
            return Some(if (l.v720 != 0_i64) { 1990 } else { 1993 });
        }
        1990 => {
            let _ = ((l.v721 as i64), (l.v720.wrapping_add(8_i64)));
            return Some(if (l.v720 != 4_i64) { 1991 } else { 1992 });
        }
        1991 => {
            l.v721 = (((0.0_f64).to_bits() as i64) as f64);
            return Some(1992);
        }
        1992 => {
            let _ = ((l.v921 as i64), (l.v721 as i64));
            return Some(1994);
        }
        1993 => {
            let _ = ((l.v921 as i64), 0_i64);
            return Some(1994);
        }
        1994 => {
            l.v978 = (l.v959 as i128);
            l.v938 = ((l.v959.wrapping_add(4_i64)) as i128);
            l.v963 = ((l.v959.wrapping_add(8_i64)) as i128);
            l.v970 = ((l.v959.wrapping_add(12_i64)) as i128);
            l.v925 = ((l.v959.wrapping_add(2_i64)) as f64);
            l.v933 = ((l.v959.wrapping_add(6_i64)) as f64);
            l.v932 = ((l.v959.wrapping_add(10_i64)) as f64);
            l.v943 = ((l.v959.wrapping_add(14_i64)) as f64);
            l.ptr = 0_i64;
            return Some(1995);
        }
        1995 => {
            return Some(if true { 1996 } else { 2105 });
        }
        1996 => {
            return Some(1997);
        }
        1997 => {
            return Some(1998);
        }
        1998 => {
            return Some(if ((l.ptr == 0_i64) || (l.ptr == (l.v929 as i64))) { 1999 } else { 2003 });
        }
        1999 => {
            return Some(if (((l.v921 as i64) == 0_i64) || ({ let _ = ({ l.v722 = ((l.v921 as i64).wrapping_add(16_i64)); (l.v722 as i64) }); ({ let _ = ({ let _ = (l.n as i64); ((l.v921 as i64).wrapping_add(8_i64)) }); ({ let _ = ({ l.v929 = (((l.n as i64).wrapping_add((32_i64.wrapping_mul(((l.v921 as i64).wrapping_add(16_i64)))))) as u64); (l.v929 as i64) }); (l.v722 == 0_i64) }) }) })) { 2000 } else { 2002 });
        }
        _ => None,
    }
}

// split-helper 51/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=2000..2040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part50(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2000 => {
            l.v674 = ((l.v947 as i64) as i8);
            l.v359 = l.v922;
            l.v685 = (l.v918.wrapping_add(0_i64));
            l.v689 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v691 = l.v915;
            l.v690 = (l.src.wrapping_add(0_i64));
            return Some(1948);
        }
        2001 => {
            return Some(2002);
        }
        2002 => {
            let _ = ((l.v921 as i64), 0_i64);
            return Some(2004);
        }
        2003 => {
            let _ = ((l.n as i64), l.ptr);
            return Some(2004);
        }
        2004 => {
            l.ptr = ((l.n as i64).wrapping_add(32_i64));
            return Some(if ((l.n as i64) != 5_i64) { 1997 } else { 2005 });
        }
        2005 => {
            l.v723 = ((l.n as i64).wrapping_add(8_i64));
            return Some(if (l.v723 != 0_i64) { 2006 } else { 2033 });
        }
        2006 => {
            l.v724 = ((l.n as i64).wrapping_add(16_i64));
            return Some(2007);
        }
        2007 => {
            l.v725 = (l.v723.wrapping_add(360_i64));
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), (l.v723.wrapping_add(626_i64)));
            l.v726 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v931 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v727 = (0_i64 as f64);
            return Some(2008);
        }
        2008 => {
            return Some(if (l.v726 == 0_i64) { 2009 } else { 2015 });
        }
        2009 => {
            l.v727 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(2010);
        }
        2010 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 2011 } else { 2013 });
        }
        2011 => {
            return Some(2034);
        }
        2012 => {
            return Some(2013);
        }
        2013 => {
            l.v723 = (l.v723.wrapping_add(((8_i64.wrapping_mul((l.v727 as i64))).wrapping_add(632_i64))));
            return Some(2007);
        }
        2014 => {
            return Some(2015);
        }
        2015 => {
            l.v728 = (l.v725.wrapping_add(24_i64));
            l.v729 = ((l.v725.wrapping_add(16_i64)) as u64);
            l.v730 = (((l.v729 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v729 as i64) >= 4_i64) { 2016 } else { 2017 });
        }
        2016 => {
            l.v729 = (4_i64 as u64);
            return Some(2017);
        }
        2017 => {
            l.v731 = ((l.v730 as i64).wrapping_neg());
            l.v732 = (memcmp(&[0_i64, (l.v725.wrapping_add(8_i64)), (l.v729 as i64)]) as i32);
            return Some(if ((l.v732 as i64) != 0_i64) { 2018 } else { 2019 });
        }
        2018 => {
            l.v731 = (l.v732 as i64);
            return Some(2019);
        }
        2019 => {
            l.v733 = (((if (l.v731 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v731 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            // ++*(_QWORD *)&v727;
            l.v726 = (l.v726 as i64).wrapping_sub(24_i64);
            l.v725 = l.v728;
            return Some(if ((l.v733 as i64) == 1_i64) { 2008 } else { 2020 });
        }
        2020 => {
            return Some(if ((l.v733 as i64) != 0_i64) { 2021 } else { 2023 });
        }
        2021 => {
            return Some(2010);
        }
        2022 => {
            return Some(2023);
        }
        2023 => {
            l.v734 = (32_i64.wrapping_mul((l.v727 as i64)));
            return Some(if ((l.v723.wrapping_add(l.v734)) == 2_i64) { 2024 } else { 2028 });
        }
        2024 => {
            l.v759 = (l.v734.wrapping_add(l.v723));
            return Some(if (((l.v759.wrapping_add(8_i64)) != 0_i64) || ((l.v759.wrapping_add(16_i64)) != 4_i64)) { 2025 } else { 2027 });
        }
        2025 => {
            return Some(1998);
        }
        2026 => {
            return Some(2027);
        }
        2027 => {
            return Some(2032);
        }
        2028 => {
            return Some(if ((l.v723.wrapping_add(l.v734)) != 0_i64) { 2029 } else { 2031 });
        }
        2029 => {
            return Some(1998);
        }
        2030 => {
            return Some(2031);
        }
        2031 => {
            return Some(2032);
        }
        2032 => {
            return Some(2033);
        }
        2033 => {
            return Some(2034);
        }
        2034 => {
            l.v735 = ((l.n as i64).wrapping_add(8_i64));
            return Some(if (l.v735 != 0_i64) { 2035 } else { 2104 });
        }
        2035 => {
            l.v736 = ((l.n as i64).wrapping_add(16_i64));
            return Some(2036);
        }
        2036 => {
            l.v737 = (l.v735.wrapping_add(360_i64));
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), (l.v735.wrapping_add(626_i64)));
            l.v738 = (3_i64.wrapping_mul((8_i64.wrapping_mul(((((l.v931 as i64).wrapping_add(0_i64)) as u32) as i64)))));
            l.v739 = (0_i64 as f64);
            return Some(2037);
        }
        2037 => {
            return Some(if (l.v738 == 0_i64) { 2038 } else { 2044 });
        }
        2038 => {
            l.v739 = (((l.v931 as i64).wrapping_add(0_i64)) as f64);
            return Some(2039);
        }
        2039 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 2040 } else { 2042 });
        }
        _ => None,
    }
}

// split-helper 52/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=2040..2080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part51(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_177ccd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d140 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2040 => {
            return Some(1998);
        }
        2041 => {
            return Some(2042);
        }
        2042 => {
            l.v735 = (l.v735.wrapping_add(((8_i64.wrapping_mul((l.v739 as i64))).wrapping_add(632_i64))));
            return Some(2036);
        }
        2043 => {
            return Some(2044);
        }
        2044 => {
            l.v740 = (l.v737.wrapping_add(24_i64));
            l.v741 = ((l.v737.wrapping_add(16_i64)) as u64);
            l.v742 = (((l.v741 as i64).wrapping_sub(10_i64)) as u64);
            return Some(if ((l.v741 as i64) >= 10_i64) { 2045 } else { 2046 });
        }
        2045 => {
            l.v741 = (10_i64 as u64);
            return Some(2046);
        }
        2046 => {
            l.v743 = ((l.v742 as i64).wrapping_neg());
            l.v744 = (memcmp(&[0_i64, (l.v737.wrapping_add(8_i64)), (l.v741 as i64)]) as i32);
            return Some(if ((l.v744 as i64) != 0_i64) { 2047 } else { 2048 });
        }
        2047 => {
            l.v743 = (l.v744 as i64);
            return Some(2048);
        }
        2048 => {
            l.v745 = (((if (l.v743 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v743 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            // ++*(_QWORD *)&v739;
            l.v738 = (l.v738 as i64).wrapping_sub(24_i64);
            l.v737 = l.v740;
            return Some(if ((l.v745 as i64) == 1_i64) { 2037 } else { 2049 });
        }
        2049 => {
            return Some(if ((l.v745 as i64) != 0_i64) { 2050 } else { 2052 });
        }
        2050 => {
            return Some(2039);
        }
        2051 => {
            return Some(2052);
        }
        2052 => {
            l.v746 = (32_i64.wrapping_mul((l.v739 as i64)));
            return Some(if ((l.v735.wrapping_add(l.v746)) == 5_i64) { 2053 } else { 2103 });
        }
        2053 => {
            l.v747 = (l.v746.wrapping_add(l.v735));
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), (l.v747.wrapping_add(8_i64)));
            return Some(if (((l.v931 as i64).wrapping_add(0_i64)) != 0_i64) { 2054 } else { 2102 });
        }
        2054 => {
            l.v748 = (l.v747.wrapping_add(16_i64));
            return Some(2055);
        }
        2055 => {
            l.v749 = (((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(360_i64));
            l.v750 = (((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(626_i64));
            l.v751 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v750))));
            l.v752 = -1_i64;
            return Some(2056);
        }
        2056 => {
            return Some(if (l.v751 == 0_i64) { 2057 } else { 2063 });
        }
        2057 => {
            l.v752 = l.v750;
            return Some(2058);
        }
        2058 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v67 as i64) != 0_i64) { 2059 } else { 2061 });
        }
        2059 => {
            return Some(1998);
        }
        2060 => {
            return Some(2061);
        }
        2061 => {
            let _ = (((l.v931 as i64).wrapping_add(0_i64)), (((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(((8_i64.wrapping_mul(l.v752)).wrapping_add(632_i64)))));
            return Some(2055);
        }
        2062 => {
            return Some(2063);
        }
        2063 => {
            l.v753 = (l.v749.wrapping_add(24_i64));
            l.v754 = ((l.v749.wrapping_add(16_i64)) as u64);
            l.v755 = (((l.v754 as i64).wrapping_sub(8_i64)) as u64);
            return Some(if ((l.v754 as i64) >= 8_i64) { 2064 } else { 2065 });
        }
        2064 => {
            l.v754 = (8_i64 as u64);
            return Some(2065);
        }
        2065 => {
            l.v756 = ((l.v755 as i64).wrapping_neg());
            l.v757 = (memcmp(&[0_i64, (l.v749.wrapping_add(8_i64)), (l.v754 as i64)]) as i32);
            return Some(if ((l.v757 as i64) != 0_i64) { 2066 } else { 2067 });
        }
        2066 => {
            l.v756 = (l.v757 as i64);
            return Some(2067);
        }
        2067 => {
            l.v758 = (((if (l.v756 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v756 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v752 = (l.v752 as i64).wrapping_add(1_i64) as i64;
            l.v751 = (l.v751 as i64).wrapping_sub(24_i64);
            l.v749 = l.v753;
            return Some(if ((l.v758 as i64) == 1_i64) { 2056 } else { 2068 });
        }
        2068 => {
            return Some(if ((l.v758 as i64) != 0_i64) { 2069 } else { 2071 });
        }
        2069 => {
            return Some(2058);
        }
        2070 => {
            return Some(2071);
        }
        2071 => {
            l.v760 = (32_i64.wrapping_mul(l.v752));
            return Some(if (((((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(l.v760)) == 2_i64) && ((l.v760.wrapping_add((((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(8_i64)))) == 0_i64)) { 2072 } else { 2101 });
        }
        2072 => {
            let _ = sub_57c730(&[0_i64, (l.v947 as i64), (l.v923 as i64), l.v928, (l.v760.wrapping_add((((l.v931 as i64).wrapping_add(0_i64)).wrapping_add(16_i64))))]);
            l.v761 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 2073 } else { 2100 });
        }
        2073 => {
            l.v762 = ((0_i64.wrapping_add(1_i64)) as i128);
            l.v763 = sub_177ccd0(&[0_i64, 7_i64]);
            let _ = sub_57d140(&[0_i64, (l.v947 as i64), (l.v923 as i64), l.v928, l.v763]);
            l.v764 = (0_i64.wrapping_add(0_i64));
            return Some(if ((0_i64.wrapping_add(0_i64)) == -1_i64) { 2074 } else { 2075 });
        }
        2074 => {
            l.v765 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { ((l.v762 as i64).wrapping_add(1_i64)).wrapping_div(_d) } }) as u64);
            return Some(2076);
        }
        2075 => {
            l.v765 = ((0_i64.wrapping_add(2_i64)) as u64);
            return Some(2076);
        }
        2076 => {
            return Some(if ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v765 as i64).wrapping_div(_d) } }))) != 0_i64) { 2077 } else { 2095 });
        }
        2077 => {
            l.v766 = ((3_i64.wrapping_mul(({ let _d = 3_i64; if _d == 0 { 0_i64 } else { (l.v765 as i64).wrapping_div(_d) } }))) as u64);
            l.v940 = ((0_i64.wrapping_add(2_i64)) as u64);
            l.v942 = (0_i64.wrapping_add(1_i64));
            l.v767 = (0_i64 as u64);
            return Some(2078);
        }
        2078 => {
            return Some(if ((l.v920 as i64) >= ((l.v939 as i64).wrapping_add(0_i64))) { 2079 } else { 2081 });
        }
        2079 => {
            return Some(2094);
        }
        _ => None,
    }
}

// split-helper 53/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=2080..2120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part52(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let sub_1819f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2080 => {
            return Some(2081);
        }
        2081 => {
            l.v768 = ((l.v767 as i64) as u64);
            return Some(if (l.v764 != -1_i64) { 2082 } else { 2085 });
        }
        2082 => {
            return Some(if ((l.v767 as i64) >= (l.v940 as i64)) { 2083 } else { 2084 });
        }
        2083 => {
            let _ = sub_172658(&[(l.v767 as i64), (l.v940 as i64), 0_i64]);
            return Some(2084);
        }
        2084 => {
            l.v768 = ((l.v942.wrapping_add((8_i64.wrapping_mul((l.v767 as i64))))) as u64);
            return Some(2085);
        }
        2085 => {
            l.v769 = (3_i64.wrapping_mul((l.v768 as i64)));
            return Some(if ((3_i64.wrapping_mul((l.v768 as i64))) >= ((l.v762 as i64).wrapping_add(1_i64))) { 2086 } else { 2087 });
        }
        2086 => {
            let _ = sub_172658(&[l.v769, ((l.v762 as i64).wrapping_add(1_i64)), 0_i64]);
            return Some(2087);
        }
        2087 => {
            return Some(if ((l.v769.wrapping_add(1_i64)) >= ((l.v762 as i64).wrapping_add(1_i64))) { 2088 } else { 2089 });
        }
        2088 => {
            let _ = sub_172658(&[(l.v769.wrapping_add(1_i64)), ((l.v762 as i64).wrapping_add(1_i64)), 0_i64]);
            return Some(2089);
        }
        2089 => {
            return Some(if ((l.v769.wrapping_add(2_i64)) >= ((l.v762 as i64).wrapping_add(1_i64))) { 2090 } else { 2091 });
        }
        2090 => {
            let _ = sub_172658(&[(l.v769.wrapping_add(2_i64)), ((l.v762 as i64).wrapping_add(1_i64)), 0_i64]);
            return Some(2091);
        }
        2091 => {
            l.v971 = (((l.v762 as i64).wrapping_add((24_i64.wrapping_mul((l.v768 as i64))))) as i128);
            l.v931 = (((l.v762 as i64).wrapping_add(((24_i64.wrapping_mul((l.v768 as i64))).wrapping_add(8_i64)))) as i128);
            l.n = (((l.v762 as i64).wrapping_add(((24_i64.wrapping_mul((l.v768 as i64))).wrapping_add(16_i64)))) as u128);
            return Some(if (((0_i64.wrapping_add(0_i64)).wrapping_sub((l.v920 as i64))) <= 0_i64) { 2092 } else { 2093 });
        }
        2092 => {
            let _ = sub_1819f0(&[0_i64, (l.v920 as i64), 3_i64, 8_i64, 8_i64]);
            let _ = ((l.v920 as i64), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.dest.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(2093);
        }
        2093 => {
            l.v770 = ((((l.n as i64).wrapping_mul((l.v932 as i64))).wrapping_add(((((l.v931 as i64).wrapping_add(0_i64)).wrapping_mul((l.v933 as i64))).wrapping_add(((((l.v971 as i64).wrapping_add(0_i64)).wrapping_mul((l.v925 as i64))).wrapping_add((l.v943 as i64))))))) as f64);
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add((8_i64.wrapping_mul((l.v920 as i64))))), _mm_add_pd(&[_mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.n as i64), (l.n as i64)]), (l.v963 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v931 as i64), (l.v931 as i64)]), (l.v938 as i64)]), _mm_mul_pd(&[_mm_unpacklo_pd(&[(l.v971 as i64), (l.v971 as i64)]), (l.v978 as i64)])])]), (l.v970 as i64)]));
            let _ = (((l.dest.wrapping_add(0_i64)).wrapping_add(((l.v920 as i64).wrapping_add(2_i64)))), (l.v770 as i64));
            let _ = ((l.v920 as i64), ((l.v920 as i64).wrapping_add(3_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.v920 as i64));
            l.v767 = (l.v767 as i64).wrapping_add(1_i64) as u64;
            return Some(if ((l.v766 as i64) != (l.v767 as i64)) { 2078 } else { 2094 });
        }
        2094 => {
            return Some(2095);
        }
        2095 => {
            return Some(if (l.v764 > 0_i64) { 2096 } else { 2097 });
        }
        2096 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(2097);
        }
        2097 => {
            return Some(if (l.v761 != 0_i64) { 2098 } else { 2099 });
        }
        2098 => {
            let _ = free(&[(l.v762 as i64)]);
            return Some(2099);
        }
        2099 => {
            return Some(2100);
        }
        2100 => {
            return Some(2101);
        }
        2101 => {
            return Some(2102);
        }
        2102 => {
            return Some(2103);
        }
        2103 => {
            return Some(2104);
        }
        2104 => {
            return Some(1995);
        }
        2105 => {
            return Some(2106);
        }
        2106 => {
            return Some(1949);
        }
        2107 => {
            return Some(2108);
        }
        2108 => {
            return Some(2109);
        }
        2109 => {
            l.v67 = ((if (0_i64 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v67 as i64) != 0_i64)) { 2110 } else { 2112 });
        }
        2110 => {
            l.v709 = (((l.v709 as i64).wrapping_add(((8_i64.wrapping_mul(l.v712)).wrapping_add(632_i64)))) as f64);
            return Some(1978);
        }
        2111 => {
            return Some(2112);
        }
        2112 => {
            l.v359 = l.v922;
            return Some(2113);
        }
        2113 => {
            l.v685 = (l.v918.wrapping_add(0_i64));
            l.v689 = ((l.v916 as i64).wrapping_add(0_i64));
            l.v691 = l.v915;
            l.v690 = (l.src.wrapping_add(0_i64));
            return Some(1949);
        }
        2114 => {
            return Some(2115);
        }
        2115 => {
            return Some(2116);
        }
        2116 => {
            return Some(1949);
        }
        2117 => {
            return Some(2118);
        }
        2118 => {
            return Some(2120);
        }
        2119 => {
            return Some(1949);
        }
        _ => None,
    }
}

// split-helper 54/54 | addr=0x57e690 | source=crates/kr-airig/src/lib.rs:615 | blocks=2120..2152
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_57e690_part53(l: &mut Locals57E690, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_17772f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57d8a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57dda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        2120 => {
            return Some(if (l.v685 != 0_i64) { 2121 } else { 2125 });
        }
        2121 => {
            l.v694 = (l.v685.wrapping_add(2_i64));
            return Some(if (l.v694 != 0_i64) { 2122 } else { 2124 });
        }
        2122 => {
            l.v693 = (l.v685.wrapping_add(1_i64));
            l.v689 = (l.v693.wrapping_add((32_i64.wrapping_mul(l.v694))));
            l.v685 = 0_i64;
            return Some(1952);
        }
        2123 => {
            return Some(2124);
        }
        2124 => {
            return Some(2125);
        }
        2125 => {
            l.v345 = ((9_i64.wrapping_mul(({ let _d = 9_i64; if _d == 0 { 0_i64 } else { (l.v920 as i64).wrapping_div(_d) } }))) as u64);
            let _ = (0_i64, 0_i64);
            l.v362 = (((l.v950 as i64).wrapping_add(0_i64)) as u64);
            l.v360 = (l.v913 as i64);
            l.v361 = ((l.v927 as i64) as f64);
            l.v363 = (l.v917.wrapping_add(0_i64));
            return Some(2126);
        }
        2126 => {
            l.v771 = (0_i64 as i128);
            l.v772 = ((0_i64.wrapping_add(2_i64)) as i128);
            let _ = ((l.v359.wrapping_add(7_i64)), (l.v965 as i64));
            let _ = ((l.v359.wrapping_add(5_i64)), (l.v772 as i64));
            let _ = ((l.v359.wrapping_add(3_i64)), (l.v771 as i64));
            l.v773 = ((l.v991 as i64) as i128);
            l.v774 = ((l.v992 as i64) as i128);
            let _ = ((l.v359.wrapping_add(9_i64)), (l.v990 as i64));
            let _ = ((l.v359.wrapping_add(11_i64)), (l.v773 as i64));
            let _ = ((l.v359.wrapping_add(13_i64)), (l.v774 as i64));
            let _ = (l.v359, (l.v973 as i64));
            let _ = ((l.v359.wrapping_add(1_i64)), (l.v930 as i64));
            let _ = ((l.v359.wrapping_add(2_i64)), (l.v962 as i64));
            let _ = ((l.v359.wrapping_add(15_i64)), (l.v361 as i64));
            let _ = ((l.v359.wrapping_add(16_i64)), l.v360);
            let _ = ((l.v359.wrapping_add(17_i64)), l.v363);
            let _ = ((l.v359.wrapping_add(18_i64)), (l.v362 as i64));
            let _ = ((l.v359.wrapping_add(19_i64)), 0_i64);
            let _ = ((l.v359.wrapping_add(21_i64)), (l.v345 as i64));
            return Some(if ((l.v947 as i64) >= 3_i64) { 2127 } else { 2149 });
        }
        2127 => {
            return Some(if ((l.v947 as i64) == 3_i64) { 2128 } else { 2132 });
        }
        2128 => {
            return Some(if ((l.v948 as i64) != 0_i64) { 2129 } else { 2131 });
        }
        2129 => {
            l.v776 = ((l.v948 as i64).wrapping_add(1_i64));
            return Some(2130);
        }
        2130 => {
            let _ = free(&[l.v776]);
            return Some(2131);
        }
        2131 => {
            return Some(2148);
        }
        2132 => {
            return Some(if ((l.v947 as i64) == 4_i64) { 2133 } else { 2137 });
        }
        2133 => {
            l.v775 = ((l.v948 as i64).wrapping_add(1_i64));
            let _ = sub_57d8a0(&[((l.v948 as i64).wrapping_add(1_i64)), l.v966]);
            return Some(if ((l.v948 as i64) != 0_i64) { 2134 } else { 2136 });
        }
        2134 => {
            l.v776 = l.v775;
            return Some(2130);
        }
        2135 => {
            return Some(2136);
        }
        2136 => {
            return Some(2147);
        }
        2137 => {
            return Some(if ((l.v948 as i64) != 0_i64) { 2138 } else { 2139 });
        }
        2138 => {
            let _ = ((l.v959.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(2_i64)), (l.v948 as i64));
            let _ = ((l.v959.wrapping_add(5_i64)), 0_i64);
            let _ = ((l.v959.wrapping_add(6_i64)), (l.v948 as i64));
            l.v777 = 1_i64;
            return Some(2140);
        }
        2139 => {
            l.v777 = 0_i64;
            l.v966 = 0_i64;
            return Some(2140);
        }
        2140 => {
            let _ = ((l.v959.wrapping_add(0_i64)), l.v777);
            let _ = ((l.v959.wrapping_add(4_i64)), l.v777);
            let _ = ((l.v959.wrapping_add(8_i64)), l.v966);
            return Some(2141);
        }
        2141 => {
            return Some(if true { 2142 } else { 2146 });
        }
        2142 => {
            let _ = sub_17772f0(&[0_i64, l.v959]);
            return Some(if ((0_i64.wrapping_add(0_i64)) == 0_i64) { 2143 } else { 2145 });
        }
        2143 => {
            return Some(2146);
        }
        2144 => {
            return Some(2145);
        }
        2145 => {
            let _ = sub_57dda0(&[0_i64]);
            return Some(2141);
        }
        2146 => {
            return Some(2147);
        }
        2147 => {
            return Some(2148);
        }
        2148 => {
            return Some(2149);
        }
        2149 => {
            return Some(if (l.v924 > 0_i64) { 2150 } else { 2151 });
        }
        2150 => {
            let _ = free(&[(l.v946.wrapping_add(0_i64))]);
            return Some(2151);
        }
        2151 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x57e690 | size=28576B | source=crates/kr-airig/src/lib.rs:615
// attributed_module=kr_airig | attr_crate=kr-airig | attr_source=crates/kr-airig/src/lib.rs:92 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57e690(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i64, mut a5: i32) {
    let mut l = Locals57E690 {
        a1,
        a2,
        a3,
        a4,
        a5,
        dest: 0_i64,
        i: 0_i64,
        n: 0_u128,
        ptr: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0.0_f64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_u64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i32,
        v112: 0_i8,
        v113: 0_i64,
        v114: 0_u64,
        v115: 0_i64,
        v116: 0.0_f64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_u64,
        v122: 0_u64,
        v123: 0_i64,
        v124: 0_i32,
        v125: 0_i8,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_u64,
        v135: 0_u64,
        v136: 0_i64,
        v137: 0_i32,
        v138: 0_i8,
        v139: false,
        v14: 0_i64,
        v140: 0.0_f64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0.0_f64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i32,
        v152: 0_i8,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_u64,
        v161: 0_u64,
        v162: 0_i64,
        v163: 0_i32,
        v164: 0_i8,
        v165: 0_i64,
        v166: 0_i64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i8,
        v17: 0_u64,
        v170: 0_i64,
        v171: 0_i64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_i64,
        v176: 0_u64,
        v177: 0_u64,
        v178: 0_i64,
        v179: 0_i32,
        v18: 0_u64,
        v180: 0_i8,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_i64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_i64,
        v187: 0_i64,
        v188: 0_i64,
        v189: 0_u64,
        v19: 0_i32,
        v190: 0_u64,
        v191: 0_i64,
        v192: 0_i32,
        v193: 0_i8,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_u64,
        v199: 0_i128,
        v20: 0_i64,
        v200: 0.0_f64,
        v201: 0_i64,
        v202: 0_u64,
        v203: 0.0_f64,
        v204: 0_u64,
        v205: 0_u64,
        v206: 0.0_f32,
        v207: 0.0_f32,
        v208: 0.0_f32,
        v209: 0.0_f32,
        v21: 0_i64,
        v210: 0.0_f32,
        v211: 0_u64,
        v212: 0_u64,
        v213: 0_u64,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0.0_f32,
        v217: 0.0_f64,
        v218: 0.0_f32,
        v219: 0.0_f32,
        v22: 0_i64,
        v220: 0.0_f32,
        v221: 0.0_f32,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_u64,
        v226: 0_u64,
        v227: 0_i128,
        v228: 0_i128,
        v229: 0_i128,
        v23: 0_i64,
        v230: 0_i64,
        v231: 0_u64,
        v232: 0_i128,
        v234: 0_i64,
        v235: 0_i64,
        v236: 0_i64,
        v239: 0_i8,
        v24: 0_u64,
        v240: 0_i64,
        v241: 0_i64,
        v242: 0_i64,
        v243: 0_i64,
        v244: 0_i64,
        v245: 0_i64,
        v246: 0_i64,
        v247: 0_i64,
        v248: 0_i64,
        v249: 0_i64,
        v25: 0_i64,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_u64,
        v26: 0_i64,
        v260: 0_u64,
        v261: 0_i64,
        v262: 0_i32,
        v263: 0_i8,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v274: 0_i64,
        v275: 0_i32,
        v276: 0_i128,
        v277: 0_u64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i64,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_u64,
        v288: 0_u64,
        v289: 0_i64,
        v29: 0_u64,
        v290: 0_i32,
        v291: 0_i8,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i64,
        v296: 0_i64,
        v297: 0_u64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_i64,
        v302: 0_i64,
        v304: 0_i64,
        v305: 0_i32,
        v307: 0_u64,
        v308: 0_i64,
        v309: 0_u64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_u64,
        v312: 0_i64,
        v313: 0_u64,
        v315: 0_i64,
        v317: 0_i8,
        v318: 0_i128,
        v319: 0_u64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_i64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i64,
        v326: 0_i64,
        v327: 0_i64,
        v329: 0_i64,
        v33: 0_u64,
        v330: 0_i64,
        v331: 0_u64,
        v333: 0_i64,
        v335: 0_i8,
        v336: 0_i128,
        v337: 0_u64,
        v338: 0_i64,
        v339: 0_i64,
        v34: 0_i64,
        v340: 0_i64,
        v341: 0_i64,
        v342: 0_i64,
        v345: 0_u64,
        v346: 0.0_f64,
        v347: 0_i64,
        v348: 0_u64,
        v349: 0_i64,
        v35: 0_i8,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_u64,
        v355: 0_u64,
        v356: 0_i64,
        v357: 0_i32,
        v358: 0_i8,
        v359: 0_i64,
        v36: 0_i64,
        v360: 0_i64,
        v361: 0.0_f64,
        v362: 0_u64,
        v363: 0_i64,
        v364: 0_i64,
        v365: 0_i64,
        v366: 0_i64,
        v367: 0_i64,
        v368: 0_i64,
        v369: 0_i64,
        v37: 0_i64,
        v370: 0_u64,
        v371: 0_u64,
        v372: 0_i64,
        v373: 0_i32,
        v374: 0_i8,
        v375: 0_i64,
        v376: 0_i64,
        v377: 0_i64,
        v378: 0_i64,
        v379: 0_i64,
        v38: 0_i64,
        v380: 0.0_f64,
        v381: 0_i64,
        v382: 0_i64,
        v383: 0_i64,
        v384: 0_i64,
        v385: 0_u64,
        v386: 0_u64,
        v387: 0_i64,
        v388: 0_i32,
        v389: 0_i8,
        v39: 0_i64,
        v390: 0_i64,
        v391: 0.0_f64,
        v392: 0_u64,
        v393: 0_u64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_u64,
        v397: 0_u64,
        v398: 0_u64,
        v399: 0_i64,
        v40: 0_i64,
        v400: 0_i32,
        v401: 0_i8,
        v402: 0_i64,
        v403: 0_i64,
        v404: 0_u64,
        v405: 0_i64,
        v406: 0_i64,
        v407: 0_i64,
        v408: 0_i64,
        v409: 0_i64,
        v41: 0_u64,
        v410: 0_i64,
        v411: 0_u64,
        v412: 0_u64,
        v413: 0_i64,
        v414: 0_i32,
        v415: 0_i8,
        v416: 0_i64,
        v417: 0_u64,
        v418: 0.0_f64,
        v419: 0_i64,
        v42: 0_u64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_i64,
        v423: 0_i64,
        v424: 0_i64,
        v425: 0_u64,
        v426: 0_u64,
        v427: 0_i64,
        v428: 0_i32,
        v429: 0_i8,
        v43: 0_i64,
        v430: 0_i64,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_u64,
        v437: 0_i64,
        v438: 0_u64,
        v439: 0_i64,
        v44: 0_i32,
        v440: 0_i64,
        v441: 0_u64,
        v442: 0_u64,
        v443: 0_u64,
        v444: 0_i64,
        v445: 0_i32,
        v446: 0_i8,
        v447: 0_i64,
        v448: 0_u64,
        v449: 0_i64,
        v45: 0_i8,
        v450: 0_u64,
        v451: 0_u64,
        v452: 0_i64,
        v453: 0_i64,
        v454: 0_i64,
        v455: 0_u64,
        v456: 0_u64,
        v457: 0_u64,
        v458: 0_i64,
        v459: 0_i32,
        v46: 0_i64,
        v460: 0_i8,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_u64,
        v469: 0_u64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i32,
        v472: 0_i8,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v478: 0_u64,
        v479: 0_u64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_u64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_u64,
        v486: 0.0_f64,
        v487: 0_u64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_u64,
        v490: 0_i64,
        v491: 0_u64,
        v492: 0_i64,
        v493: 0_u64,
        v494: 0_u64,
        v495: 0_i64,
        v496: 0_i32,
        v497: 0_i8,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_u32,
        v500: 0_u64,
        v501: 0_u64,
        v502: 0_i64,
        v503: 0_i64,
        v504: 0_u64,
        v505: 0_i64,
        v506: 0_u64,
        v507: 0_u64,
        v508: 0_u64,
        v509: 0_u64,
        v51: 0_u64,
        v511: 0_u64,
        v512: 0_i64,
        v513: 0_u64,
        v514: 0_i64,
        v515: 0_i64,
        v516: 0_i64,
        v517: 0_i64,
        v518: 0_i64,
        v519: 0_i64,
        v52: 0_i64,
        v520: 0_i64,
        v521: 0_i64,
        v522: 0_i64,
        v523: 0_i64,
        v524: 0_i64,
        v525: 0_i64,
        v526: 0_i64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_i64,
        v53: 0_i64,
        v530: 0_i64,
        v531: 0_i64,
        v532: 0_i64,
        v533: 0_i64,
        v534: 0_i64,
        v535: 0_i64,
        v536: 0_i64,
        v537: 0_i64,
        v538: 0_i64,
        v539: 0_u64,
        v54: 0_i128,
        v540: 0_u64,
        v541: 0_i128,
        v542: 0_i128,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i128,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_u64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v556: 0_i8,
        v557: 0_i64,
        v558: 0_i64,
        v559: 0_u64,
        v56: 0_i64,
        v560: 0.0_f64,
        v561: 0.0_f64,
        v562: 0.0_f64,
        v563: 0.0_f64,
        v564: 0.0_f64,
        v565: 0.0_f64,
        v566: 0.0_f64,
        v567: 0.0_f64,
        v568: 0.0_f64,
        v569: 0.0_f64,
        v57: 0.0_f64,
        v570: 0_i64,
        v571: 0_u64,
        v572: 0_i64,
        v573: 0_i8,
        v574: 0_u64,
        v575: 0.0_f64,
        v576: 0.0_f64,
        v577: 0.0_f64,
        v578: 0.0_f64,
        v579: 0.0_f64,
        v58: 0_i64,
        v580: 0.0_f64,
        v581: 0_i64,
        v582: 0_i64,
        v583: 0_i64,
        v585: 0.0_f64,
        v586: 0_u64,
        v587: 0.0_f64,
        v588: 0.0_f64,
        v589: 0.0_f64,
        v59: 0_i64,
        v590: 0_i64,
        v591: 0_u64,
        v592: 0_u64,
        v594: 0_i128,
        v595: 0_i128,
        v597: 0_u64,
        v598: 0_i64,
        v599: 0_i128,
        v6: 0_u64,
        v60: 0_i64,
        v601: 0_i32,
        v602: 0_u64,
        v603: 0_u64,
        v604: 0_u64,
        v605: 0_u16,
        v608: 0_i64,
        v609: 0_i128,
        v61: 0_i64,
        v610: 0_i128,
        v611: 0_i128,
        v612: 0_i128,
        v613: 0.0_f64,
        v614: 0_i64,
        v615: 0_i128,
        v616: 0_i128,
        v617: 0_i128,
        v618: 0_i64,
        v619: 0_i64,
        v62: 0_u64,
        v620: 0_i64,
        v621: 0_u64,
        v622: 0_i64,
        v623: 0_u64,
        v624: 0_i64,
        v625: 0_i64,
        v626: 0_u64,
        v627: 0_i64,
        v628: 0_u64,
        v629: 0_i64,
        v63: 0_u64,
        v630: 0_i64,
        v631: 0_i64,
        v632: 0.0_f32,
        v633: 0_i64,
        v634: 0_u64,
        v635: 0.0_f32,
        v636: 0.0_f32,
        v637: 0.0_f32,
        v638: 0.0_f32,
        v639: 0.0_f32,
        v64: 0_i64,
        v640: 0.0_f32,
        v641: 0.0_f32,
        v642: 0.0_f32,
        v643: 0_i64,
        v644: 0_u64,
        v645: 0_u64,
        v646: 0_i64,
        v647: 0_i64,
        v648: 0_u64,
        v649: 0_u64,
        v65: 0_i32,
        v650: 0_i128,
        v651: 0_u64,
        v652: 0.0_f64,
        v653: 0.0_f64,
        v654: 0_i128,
        v655: 0_i128,
        v656: 0_u64,
        v657: 0.0_f64,
        v658: 0_i128,
        v659: 0_i128,
        v66: 0_i8,
        v660: 0.0_f64,
        v661: 0.0_f64,
        v662: 0_u64,
        v663: 0_i64,
        v664: 0_i128,
        v665: 0_i128,
        v666: 0_i128,
        v667: 0_i64,
        v668: 0_i64,
        v669: 0_i64,
        v67: false,
        v670: 0_i64,
        v672: 0_i128,
        v673: 0_i64,
        v674: 0_i8,
        v675: 0_i64,
        v676: 0_i64,
        v677: 0_i64,
        v678: 0_i64,
        v679: 0_i64,
        v68: 0_i64,
        v680: 0_u64,
        v681: 0_u64,
        v682: 0_i64,
        v683: 0_i32,
        v684: 0_i8,
        v685: 0_i64,
        v686: 0_i64,
        v687: 0.0_f64,
        v688: 0_i64,
        v689: 0_i64,
        v69: 0.0_f64,
        v690: 0_i64,
        v691: 0_i64,
        v692: 0_u64,
        v693: 0_i64,
        v694: 0_i64,
        v695: 0_i64,
        v696: 0_i64,
        v697: 0_i64,
        v698: 0_i64,
        v699: 0_i64,
        v7: 0_i64,
        v70: 0.0_f64,
        v700: 0_i64,
        v701: 0_u64,
        v702: 0_u64,
        v703: 0_i64,
        v704: 0_i32,
        v705: 0_i8,
        v706: 0_i64,
        v707: 0_i64,
        v708: 0.0_f64,
        v709: 0.0_f64,
        v71: 0_i64,
        v710: 0_i64,
        v711: 0_i64,
        v712: 0_i64,
        v713: 0_i64,
        v714: 0_u64,
        v715: 0_u64,
        v716: 0_i64,
        v717: 0_i32,
        v718: 0_i8,
        v719: 0_i64,
        v72: 0_i64,
        v720: 0_i64,
        v721: 0.0_f64,
        v722: 0_i64,
        v723: 0_i64,
        v724: 0_i64,
        v725: 0_i64,
        v726: 0_i64,
        v727: 0.0_f64,
        v728: 0_i64,
        v729: 0_u64,
        v73: 0_u64,
        v730: 0_u64,
        v731: 0_i64,
        v732: 0_i32,
        v733: 0_i8,
        v734: 0_i64,
        v735: 0_i64,
        v736: 0_i64,
        v737: 0_i64,
        v738: 0_i64,
        v739: 0.0_f64,
        v74: 0_i64,
        v740: 0_i64,
        v741: 0_u64,
        v742: 0_u64,
        v743: 0_i64,
        v744: 0_i32,
        v745: 0_i8,
        v746: 0_i64,
        v747: 0_i64,
        v748: 0_i64,
        v749: 0_i64,
        v75: 0_i64,
        v750: 0_i64,
        v751: 0_i64,
        v752: 0_i64,
        v753: 0_i64,
        v754: 0_u64,
        v755: 0_u64,
        v756: 0_i64,
        v757: 0_i32,
        v758: 0_i8,
        v759: 0_i64,
        v76: 0_i64,
        v760: 0_i64,
        v761: 0_i64,
        v762: 0_i128,
        v763: 0_i64,
        v764: 0_i64,
        v765: 0_u64,
        v766: 0_u64,
        v767: 0_u64,
        v768: 0_u64,
        v769: 0_i64,
        v77: 0_i64,
        v770: 0.0_f64,
        v771: 0_i128,
        v772: 0_i128,
        v773: 0_i128,
        v774: 0_i128,
        v775: 0_i64,
        v776: 0_i64,
        v777: 0_i64,
        v778: 0_i64,
        v779: 0_u64,
        v78: 0_i64,
        v780: 0_i64,
        v781: 0_i64,
        v782: 0_u64,
        v783: 0_u64,
        v784: 0_i64,
        v785: 0_i64,
        v786: 0_i64,
        v787: 0_i64,
        v788: 0_u64,
        v789: 0_i64,
        v79: 0_i64,
        v790: 0_i128,
        v791: 0.0_f64,
        v792: 0_i64,
        v793: 0_i64,
        v794: 0_i64,
        v795: 0_i64,
        v796: 0_i64,
        v797: 0_i128,
        v798: 0_i128,
        v799: 0_i64,
        v80: 0_i64,
        v800: 0_i64,
        v801: 0_i128,
        v802: 0_i64,
        v803: 0_i64,
        v804: 0_i64,
        v805: 0_i64,
        v806: 0_i64,
        v807: 0_i64,
        v808: 0_i64,
        v809: 0_i128,
        v81: 0_u64,
        v810: 0_i64,
        v811: 0.0_f64,
        v812: 0.0_f64,
        v813: 0_i64,
        v814: 0_i64,
        v815: 0_i64,
        v816: 0_i128,
        v817: 0_i64,
        v818: 0_i64,
        v819: 0_i128,
        v82: 0_u64,
        v820: 0_i128,
        v821: 0_i128,
        v822: 0_i128,
        v823: 0_i128,
        v824: 0_i64,
        v825: 0_i128,
        v826: 0_i128,
        v827: 0_i128,
        v828: 0_i64,
        v829: 0_i128,
        v83: 0_i64,
        v830: 0_i64,
        v831: 0_i128,
        v832: 0_i128,
        v833: 0_i128,
        v834: 0_i128,
        v835: 0_i64,
        v836: 0_i128,
        v837: 0_i128,
        v838: 0_i128,
        v839: 0_i64,
        v84: 0_i32,
        v840: 0_i128,
        v841: 0_i128,
        v842: 0_i128,
        v843: 0_i128,
        v844: 0_i128,
        v845: 0_i128,
        v846: 0_i128,
        v847: 0_i64,
        v848: 0_i128,
        v849: 0_i128,
        v85: 0_i8,
        v850: 0.0_f64,
        v851: 0_i128,
        v852: 0.0_f64,
        v853: 0_i128,
        v854: 0_i64,
        v855: 0_u64,
        v856: 0_i64,
        v857: 0_i64,
        v858: 0_i64,
        v859: 0_i64,
        v86: 0_i64,
        v860: 0_i64,
        v861: 0_u64,
        v862: 0_i64,
        v863: 0_u64,
        v864: 0_i64,
        v865: 0_i64,
        v866: 0_i64,
        v867: 0_i64,
        v868: 0_i64,
        v869: 0_u64,
        v87: 0_i64,
        v870: 0_i64,
        v871: 0_i64,
        v872: 0_i64,
        v873: 0_i64,
        v874: 0_i128,
        v875: 0_u64,
        v876: 0_i64,
        v877: 0_i64,
        v878: 0_i128,
        v879: 0_i128,
        v88: 0_i64,
        v880: 0_i128,
        v881: 0_u64,
        v882: 0_i64,
        v883: 0_i64,
        v884: 0_i128,
        v885: 0_i128,
        v886: 0_i128,
        v887: 0_i128,
        v888: 0_i64,
        v889: 0_i64,
        v89: 0_i64,
        v890: 0_i128,
        v891: 0_i128,
        v892: 0_i128,
        v893: 0_i128,
        v894: 0_i64,
        v895: 0_i64,
        v896: 0_i128,
        v897: 0_i128,
        v898: 0_i128,
        v899: 0_i128,
        v9: 0_u64,
        v90: 0_i64,
        v900: 0_i64,
        v901: 0_i64,
        v902: 0_i128,
        v903: 0_i128,
        v904: 0_i128,
        v905: 0_i128,
        v906: 0_i64,
        v907: 0_i64,
        v908: 0_i128,
        v909: 0_i128,
        v91: 0_i64,
        v910: 0_i128,
        v911: 0_i128,
        v913: 0_u64,
        v915: 0_i64,
        v916: 0_i128,
        v917: 0_i64,
        v918: 0_i64,
        v92: 0_i64,
        v920: 0_u128,
        v921: 0_u128,
        v922: 0_i64,
        v923: 0_u128,
        v924: 0_i64,
        v925: 0.0_f64,
        v927: 0.0_f64,
        v928: 0_i64,
        v929: 0_u64,
        v93: 0_u64,
        v930: 0_u64,
        v931: 0_i128,
        v932: 0.0_f64,
        v933: 0.0_f64,
        v935: 0_u64,
        v936: 0_i128,
        v937: 0_i8,
        v938: 0_i128,
        v939: 0_i128,
        v94: 0_u64,
        v940: 0_u64,
        v941: 0_u64,
        v942: 0_i64,
        v943: 0.0_f64,
        v944: 0_i8,
        v945: 0_i64,
        v946: 0_i64,
        v947: 0_u64,
        v948: 0_i128,
        v949: 0_i64,
        v95: 0_i64,
        v950: 0_i128,
        v952: 0_i128,
        v953: 0_i64,
        v954: 0_i64,
        v955: 0_u64,
        v956: 0_i64,
        v957: 0_i64,
        v958: 0_u64,
        v959: 0_i64,
        v96: 0_i32,
        v960: 0.0_f64,
        v961: 0.0_f64,
        v962: 0_u64,
        v963: 0_i128,
        v965: 0_i128,
        v966: 0_i64,
        v967: 0_i64,
        v968: 0_i64,
        v969: 0_u64,
        v97: 0_i8,
        v970: 0_i128,
        v971: 0_i128,
        v972: 0_u64,
        v973: 0_u64,
        v974: 0_i64,
        v975: 0.0_f64,
        v976: 0_i64,
        v977: 0_u64,
        v978: 0_i128,
        v979: 0_u64,
        v98: 0_i64,
        v980: 0_i64,
        v981: 0_i64,
        v982: 0_i128,
        v983: 0_i128,
        v984: 0_i64,
        v985: 0_u64,
        v986: 0.0_f64,
        v987: 0_i64,
        v988: 0_i64,
        v989: 0_u64,
        v99: 0_i64,
        v990: 0_i128,
        v991: 0_i128,
        v992: 0_i128,
        v993: 0_i64,
        v994: 0.0_f64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_57e690_part0(&mut l, _pc),
            1 => sub_57e690_part1(&mut l, _pc),
            2 => sub_57e690_part2(&mut l, _pc),
            3 => sub_57e690_part3(&mut l, _pc),
            4 => sub_57e690_part4(&mut l, _pc),
            5 => sub_57e690_part5(&mut l, _pc),
            6 => sub_57e690_part6(&mut l, _pc),
            7 => sub_57e690_part7(&mut l, _pc),
            8 => sub_57e690_part8(&mut l, _pc),
            9 => sub_57e690_part9(&mut l, _pc),
            10 => sub_57e690_part10(&mut l, _pc),
            11 => sub_57e690_part11(&mut l, _pc),
            12 => sub_57e690_part12(&mut l, _pc),
            13 => sub_57e690_part13(&mut l, _pc),
            14 => sub_57e690_part14(&mut l, _pc),
            15 => sub_57e690_part15(&mut l, _pc),
            16 => sub_57e690_part16(&mut l, _pc),
            17 => sub_57e690_part17(&mut l, _pc),
            18 => sub_57e690_part18(&mut l, _pc),
            19 => sub_57e690_part19(&mut l, _pc),
            20 => sub_57e690_part20(&mut l, _pc),
            21 => sub_57e690_part21(&mut l, _pc),
            22 => sub_57e690_part22(&mut l, _pc),
            23 => sub_57e690_part23(&mut l, _pc),
            24 => sub_57e690_part24(&mut l, _pc),
            25 => sub_57e690_part25(&mut l, _pc),
            26 => sub_57e690_part26(&mut l, _pc),
            27 => sub_57e690_part27(&mut l, _pc),
            28 => sub_57e690_part28(&mut l, _pc),
            29 => sub_57e690_part29(&mut l, _pc),
            30 => sub_57e690_part30(&mut l, _pc),
            31 => sub_57e690_part31(&mut l, _pc),
            32 => sub_57e690_part32(&mut l, _pc),
            33 => sub_57e690_part33(&mut l, _pc),
            34 => sub_57e690_part34(&mut l, _pc),
            35 => sub_57e690_part35(&mut l, _pc),
            36 => sub_57e690_part36(&mut l, _pc),
            37 => sub_57e690_part37(&mut l, _pc),
            38 => sub_57e690_part38(&mut l, _pc),
            39 => sub_57e690_part39(&mut l, _pc),
            40 => sub_57e690_part40(&mut l, _pc),
            41 => sub_57e690_part41(&mut l, _pc),
            42 => sub_57e690_part42(&mut l, _pc),
            43 => sub_57e690_part43(&mut l, _pc),
            44 => sub_57e690_part44(&mut l, _pc),
            45 => sub_57e690_part45(&mut l, _pc),
            46 => sub_57e690_part46(&mut l, _pc),
            47 => sub_57e690_part47(&mut l, _pc),
            48 => sub_57e690_part48(&mut l, _pc),
            49 => sub_57e690_part49(&mut l, _pc),
            50 => sub_57e690_part50(&mut l, _pc),
            51 => sub_57e690_part51(&mut l, _pc),
            52 => sub_57e690_part52(&mut l, _pc),
            53 => sub_57e690_part53(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x57b060 | size=587B | source=crates/kr-airig/src/lib.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57b060(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut v10: i128 = 0_i128;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i128 = 0_i128;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i128 = 0_i128;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i128 = 0_i128;
    let mut v27: i128 = 0_i128;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v3: i128 = 0_i128;
    let mut v30: i128 = 0_i128;
    let mut v31: i128 = 0_i128;
    let mut v32: i128 = 0_i128;
    let mut v33: i128 = 0_i128;
    let mut v34: i128 = 0_i128;
    let mut v35: i128 = 0_i128;
    let mut v36: i128 = 0_i128;
    let mut v37: i128 = 0_i128;
    let mut v38: i128 = 0_i128;
    let mut v39: i128 = 0_i128;
    let mut v4: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v5: i128 = 0_i128;
    let mut v6: i128 = 0_i128;
    let mut v7: i128 = 0_i128;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_add_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_mul_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v3 = (_mm_unpacklo_pd(&[a3, a3]) as i128);
    v4 = (a2 as i128);
    v5 = ((a2.wrapping_add(1_i64)) as i128);
    v6 = ((a2.wrapping_add(2_i64)) as i128);
    v7 = ((a2.wrapping_add(3_i64)) as i128);
    v8 = (_mm_unpacklo_pd(&[(a3.wrapping_add(8_i64)), (a3.wrapping_add(8_i64))]) as i128);
    v9 = (_mm_add_pd(&[_mm_mul_pd(&[(v7 as i64), (v8 as i64)]), _mm_mul_pd(&[(v5 as i64), (v3 as i64)])]) as i128);
    v10 = (_mm_add_pd(&[_mm_mul_pd(&[(v8 as i64), (v6 as i64)]), _mm_mul_pd(&[(v3 as i64), a2])]) as i128);
    v11 = ((a2.wrapping_add(5_i64)) as i128);
    v12 = ((a2.wrapping_add(4_i64)) as i128);
    v13 = (_mm_unpacklo_pd(&[(a3.wrapping_add(16_i64)), (a3.wrapping_add(16_i64))]) as i128);
    v14 = (_mm_add_pd(&[_mm_mul_pd(&[(v12 as i64), (v13 as i64)]), (v10 as i64)]) as i128);
    v15 = (_mm_add_pd(&[_mm_mul_pd(&[(v13 as i64), (v11 as i64)]), (v9 as i64)]) as i128);
    v16 = ((a2.wrapping_add(6_i64)) as i128);
    v17 = ((a2.wrapping_add(7_i64)) as i128);
    v18 = (_mm_unpacklo_pd(&[(a3.wrapping_add(24_i64)), (a3.wrapping_add(24_i64))]) as i128);
    let _ = ((a1.wrapping_add(1_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v17 as i64), (v18 as i64)]), (v15 as i64)]));
    let _ = (a1, _mm_add_pd(&[_mm_mul_pd(&[(v18 as i64), (v16 as i64)]), (v14 as i64)]));
    v19 = (_mm_unpacklo_pd(&[(a3.wrapping_add(32_i64)), (a3.wrapping_add(32_i64))]) as i128);
    v20 = (_mm_unpacklo_pd(&[(a3.wrapping_add(40_i64)), (a3.wrapping_add(40_i64))]) as i128);
    v21 = (_mm_unpacklo_pd(&[(a3.wrapping_add(48_i64)), (a3.wrapping_add(48_i64))]) as i128);
    v22 = (_mm_unpacklo_pd(&[(a3.wrapping_add(56_i64)), (a3.wrapping_add(56_i64))]) as i128);
    let _ = ((a1.wrapping_add(3_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v17 as i64), (v22 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v21 as i64), (v11 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v7 as i64), (v20 as i64)]), _mm_mul_pd(&[(v5 as i64), (v19 as i64)])])])]));
    let _ = ((a1.wrapping_add(2_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v22 as i64), (v16 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v12 as i64), (v21 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v20 as i64), (v6 as i64)]), _mm_mul_pd(&[(v19 as i64), (v4 as i64)])])])]));
    v23 = (_mm_unpacklo_pd(&[(a3.wrapping_add(64_i64)), (a3.wrapping_add(64_i64))]) as i128);
    v24 = (a2 as i128);
    v25 = ((a2.wrapping_add(1_i64)) as i128);
    v26 = ((a2.wrapping_add(2_i64)) as i128);
    v27 = ((a2.wrapping_add(3_i64)) as i128);
    v28 = (_mm_unpacklo_pd(&[(a3.wrapping_add(72_i64)), (a3.wrapping_add(72_i64))]) as i128);
    v29 = (_mm_add_pd(&[_mm_mul_pd(&[(v27 as i64), (v28 as i64)]), _mm_mul_pd(&[(v25 as i64), (v23 as i64)])]) as i128);
    v30 = (_mm_add_pd(&[_mm_mul_pd(&[(v28 as i64), (v26 as i64)]), _mm_mul_pd(&[(v23 as i64), a2])]) as i128);
    v31 = ((a2.wrapping_add(5_i64)) as i128);
    v32 = ((a2.wrapping_add(4_i64)) as i128);
    v33 = (_mm_unpacklo_pd(&[(a3.wrapping_add(80_i64)), (a3.wrapping_add(80_i64))]) as i128);
    v34 = (_mm_add_pd(&[_mm_mul_pd(&[(v32 as i64), (v33 as i64)]), (v30 as i64)]) as i128);
    v35 = (_mm_add_pd(&[_mm_mul_pd(&[(v33 as i64), (v31 as i64)]), (v29 as i64)]) as i128);
    v36 = ((a2.wrapping_add(6_i64)) as i128);
    v37 = ((a2.wrapping_add(7_i64)) as i128);
    v38 = (_mm_unpacklo_pd(&[(a3.wrapping_add(88_i64)), (a3.wrapping_add(88_i64))]) as i128);
    let _ = ((a1.wrapping_add(5_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v37 as i64), (v38 as i64)]), (v35 as i64)]));
    let _ = ((a1.wrapping_add(4_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v38 as i64), (v36 as i64)]), (v34 as i64)]));
    v39 = (_mm_unpacklo_pd(&[(a3.wrapping_add(96_i64)), (a3.wrapping_add(96_i64))]) as i128);
    v40 = (_mm_unpacklo_pd(&[(a3.wrapping_add(104_i64)), (a3.wrapping_add(104_i64))]) as i128);
    v41 = (_mm_unpacklo_pd(&[(a3.wrapping_add(112_i64)), (a3.wrapping_add(112_i64))]) as i128);
    v42 = (_mm_add_pd(&[_mm_mul_pd(&[(v32 as i64), (v41 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v40 as i64), (v26 as i64)]), _mm_mul_pd(&[(v39 as i64), (v24 as i64)])])]) as i128);
    v43 = (_mm_add_pd(&[_mm_mul_pd(&[(v41 as i64), (v31 as i64)]), _mm_add_pd(&[_mm_mul_pd(&[(v27 as i64), (v40 as i64)]), _mm_mul_pd(&[(v25 as i64), (v39 as i64)])])]) as i128);
    v44 = (_mm_unpacklo_pd(&[(a3.wrapping_add(120_i64)), (a3.wrapping_add(120_i64))]) as i128);
    let _ = ((a1.wrapping_add(7_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v37 as i64), (v44 as i64)]), (v43 as i64)]));
    let _ = ((a1.wrapping_add(6_i64)), _mm_add_pd(&[_mm_mul_pd(&[(v44 as i64), (v36 as i64)]), (v42 as i64)]));
}

// evidence=ida-playable | addr=0x57b740 | size=1267B | source=crates/kr-airig/src/lib.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57b740(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: u64, mut a5: f64) {
    let mut i: i64 = 0_i64;
    let mut na: u64 = 0_u64;
    let mut ptr: i64 = 0_i64;
    let mut ptra: i64 = 0_i64;
    let mut si128: i128 = 0_i128;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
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
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: u64 = 0_u64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v43: u64 = 0_u64;
    let mut v44: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v48: i32 = 0_i32;
    let mut v49: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v50: i64 = 0_i64;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i64 = 0_i64;
    let mut v54: u64 = 0_u64;
    let mut v55: i64 = 0_i64;
    let mut v56: i64 = 0_i64;
    let mut v57: i64 = 0_i64;
    let mut v58: i64 = 0_i64;
    let mut v59: i64 = 0_i64;
    let mut v60: i128 = 0_i128;
    let mut v61: i128 = 0_i128;
    let mut v62: i128 = 0_i128;
    let mut v68: i64 = 0_i64;
    let mut v69: i64 = 0_i64;
    let mut v7: i128 = 0_i128;
    let mut v71: i64 = 0_i64;
    let mut v72: i128 = 0_i128;
    let mut v73: i128 = 0_i128;
    let mut v74: i128 = 0_i128;
    let mut v75: i128 = 0_i128;
    let mut v76: i128 = 0_i128;
    let mut v77: i128 = 0_i128;
    let mut v78: i128 = 0_i128;
    let mut v79: i128 = 0_i128;
    let mut v8: i64 = 0_i64;
    let mut v80: i128 = 0_i128;
    let mut v81: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_xor_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_57bc40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e43e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = a2;
                _pc = if ((a3 != 0_i64) && ((a2.wrapping_add(48_i64)) != 0_i64)) { 1 } else { 30 };
            }
            1 => {
                v7 = (_mm_loadu_si128(&[(a2.wrapping_add(56_i64))]) as i128);
                v72 = (_mm_xor_si128(&[_mm_shuffle_epi32(&[(v7 as i64), 68_i64]), 0_i64]) as i128);
                v73 = (_mm_xor_si128(&[_mm_shuffle_epi32(&[(v7 as i64), 238_i64]), 0_i64]) as i128);
                v74 = ((v7 as i64) as i128);
                v75 = (0_i64 as i128);
                let _ = (((v76 as i64).wrapping_add(0_i64)), 0_i64);
                let _ = sub_9e43e0(&[(v72 as i64), a3, (a4 as i64)]);
                let _ = ((((v71.wrapping_add(0_i64)) as u8) as i64), -1_i64);
                let _ = sub_9e43e0(&[(v72 as i64), v71, 1_i64]);
                v8 = (((v75 as i64).wrapping_add(1_i64)) | (((v75 as i64).wrapping_add(0_i64)).wrapping_shl((56_i64 as u32))));
                v9 = ((v8 ^ ((v73 as i64).wrapping_add(1_i64))).wrapping_add(((v72 as i64).wrapping_add(1_i64))));
                v10 = ((((v73 as i64).wrapping_add(0_i64)).wrapping_add(((v72 as i64).wrapping_add(0_i64)))) ^ ((((v73 as i64).wrapping_add(0_i64)) as u64).rotate_left(13_i64 as u32) as i64));
                v11 = (v9 ^ (((v8 ^ ((v73 as i64).wrapping_add(1_i64))) as u64).rotate_left(16_i64 as u32) as i64));
                v12 = (v10.wrapping_add(v9));
                v13 = (v11.wrapping_add((((((v73 as i64).wrapping_add(0_i64)).wrapping_add(((v72 as i64).wrapping_add(0_i64)))) as u64).rotate_left(32_i64 as u32) as i64)));
                v14 = (v12 ^ ((v10 as u64).rotate_left(17_i64 as u32) as i64));
                v15 = (v13 ^ ((v11 as u64).rotate_left(21_i64 as u32) as i64));
                v16 = (v14.wrapping_add((v8 ^ v13)));
                v17 = (v15.wrapping_add((((v12 as u64).rotate_left(32_i64 as u32) as i64) ^ 255_i64)));
                v18 = (v16 ^ ((v14 as u64).rotate_left(13_i64 as u32) as i64));
                v19 = (v17 ^ ((v15 as u64).rotate_left(16_i64 as u32) as i64));
                v20 = (v18.wrapping_add(v17));
                v21 = (v19.wrapping_add(((v16 as u64).rotate_left(32_i64 as u32) as i64)));
                v22 = (v20 ^ ((v18 as u64).rotate_left(17_i64 as u32) as i64));
                v23 = (v21 ^ ((v19 as u64).rotate_left(21_i64 as u32) as i64));
                v24 = (v22.wrapping_add(v21));
                v25 = (v23.wrapping_add(((v20 as u64).rotate_left(32_i64 as u32) as i64)));
                v26 = (v24 ^ ((v22 as u64).rotate_left(13_i64 as u32) as i64));
                v27 = (v25 ^ ((v23 as u64).rotate_left(16_i64 as u32) as i64));
                v28 = (v26.wrapping_add(v25));
                v29 = (v27.wrapping_add(((v24 as u64).rotate_left(32_i64 as u32) as i64)));
                v30 = (v28 ^ ((v26 as u64).rotate_left(17_i64 as u32) as i64));
                v31 = (v29 ^ ((v27 as u64).rotate_left(21_i64 as u32) as i64));
                v32 = (v31.wrapping_add(((v28 as u64).rotate_left(32_i64 as u32) as i64)));
                v33 = ((v30.wrapping_add(v29)) ^ ((v30 as u64).rotate_left(13_i64 as u32) as i64));
                v34 = (((v33.wrapping_add(v32)) ^ ((((v32 ^ ((v31 as u64).rotate_left(16_i64 as u32) as i64)) as u64).rotate_left(21_i64 as u32) as i64) ^ (((v33 as u64).rotate_left(17_i64 as u32) as i64) ^ (((v33.wrapping_add(v32)) as u64).rotate_left(32_i64 as u32) as i64)))) as u64);
                let _ = (0_i64, ((v34 as i64).wrapping_shr((57_i64 as u32))));
                v36 = (v5.wrapping_add(3_i64));
                ptr = v5;
                v37 = (v5.wrapping_add(4_i64));
                v38 = (_mm_cvtsi32_si128(&[((v34 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                si128 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v38 as i64), (v38 as i64)]), 0_i64]), 68_i64]) as i128);
                v40 = (-1_i64 as i128);
                v41 = 0_i64;
                i = 0_i64;
                _pc = 2;
            }
            2 => {
                _pc = if true { 3 } else { 12 };
            }
            3 => {
                v43 = ((v37 & (v34 as i64)) as u64);
                v44 = (_mm_loadu_si128(&[(v36.wrapping_add((v43 as i64)))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v44 as i64), (si128 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 5 } else { 7 };
            }
            4 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 2;
            }
            5 => {
                _pc = 12;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v44 as i64), (v40 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 9 } else { 11 };
            }
            9 => {
                v46 = 0_i64;
                _pc = 24;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                v34 = ((i.wrapping_add(((v43 as i64).wrapping_add(16_i64)))) as u64);
                _pc = 2;
            }
            12 => {
                let _ = ((v81.wrapping_add(0_i64)), (si128 as i64));
                v69 = v37;
                v68 = i;
                v80 = ((v44 as i64) as i128);
                _pc = 13;
            }
            13 => {
                _pc = if true { 14 } else { 23 };
            }
            14 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                _pc = if ((a4 as i64) == (v36.wrapping_sub(((80_i64.wrapping_mul((v37 & ((v43 as i64).wrapping_add(0_i64))))).wrapping_sub(64_i64))))) { 15 } else { 19 };
            }
            15 => {
                v46 = (v36.wrapping_sub((80_i64.wrapping_mul((v37 & ((v43 as i64).wrapping_add(0_i64)))))));
                v47 = v41;
                v48 = (({ let _ = (0_i64, [a3, (v46.wrapping_sub(72_i64)), (a4 as i64)]); 0_i64 }) as i32);
                v41 = v47;
                _pc = if ((v48 as i64) == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 23;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                si128 = (_mm_load_si128(&[v81]) as i128);
                v40 = (-1_i64 as i128);
                v37 = v69;
                i = v68;
                v44 = (_mm_load_si128(&[(v80 as i64)]) as i128);
                _pc = if (0_i64 == 0_i64) { 20 } else { 22 };
            }
            20 => {
                _pc = 8;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 13;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                v49 = (v46.wrapping_sub(56_i64));
                _pc = if (v46 == 0_i64) { 25 } else { 26 };
            }
            25 => {
                v49 = 0_i64;
                _pc = 26;
            }
            26 => {
                v5 = ptr;
                v50 = (ptr.wrapping_add(2_i64));
                _pc = if (v50 == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 32;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 35;
            }
            30 => {
                v49 = 0_i64;
                v50 = (a2.wrapping_add(16_i64));
                _pc = if (v50 == 0_i64) { 31 } else { 34 };
            }
            31 => {
                _pc = 32;
            }
            32 => {
                let _ = (a1, 0_i64);
                let _ = ((a1.wrapping_add(1_i64)), 8_i64);
                let _ = ((a1.wrapping_add(2_i64)), 0_i64);
                return;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v51 = malloc(&[(136_i64.wrapping_mul(v50))]);
                _pc = if (v51 == 0_i64) { 36 } else { 39 };
            }
            36 => {
                let _ = sub_16c973(&[8_i64, (136_i64.wrapping_mul(v50))]);
                _pc = 37;
            }
            37 => {
                let _ = sub_16c973(&[8_i64, (v50.wrapping_shl((7_i64 as u32)))]);
                // ((void (*)(void))sub_57BC40)();
                return;
            }
            38 => {
                _pc = 39;
            }
            39 => {
                v52 = v51;
                _pc = if (v50 != 1_i64) { 40 } else { 51 };
            }
            40 => {
                v53 = ((v50.wrapping_sub(1_i64)) & 7_i64);
                v52 = v51;
                _pc = if ((v50.wrapping_sub(2_i64)) < 7_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 47;
            }
            42 => {
                _pc = 43;
            }
            43 => {
                v54 = (((v50.wrapping_sub(1_i64)) & -8_i64) as u64);
                v52 = v51;
                _pc = 44;
            }
            44 => {
                let _ = (v52, 0_i64);
                let _ = ((v52.wrapping_add(17_i64)), 0_i64);
                let _ = ((v52.wrapping_add(34_i64)), 0_i64);
                let _ = ((v52.wrapping_add(51_i64)), 0_i64);
                let _ = ((v52.wrapping_add(68_i64)), 0_i64);
                let _ = ((v52.wrapping_add(85_i64)), 0_i64);
                let _ = ((v52.wrapping_add(102_i64)), 0_i64);
                let _ = ((v52.wrapping_add(119_i64)), 0_i64);
                v52 = (v52 as i64).wrapping_add(136_i64);
                v54 = ((v54 as i64).wrapping_sub(8_i64) as u64);
                _pc = if ((v54 as i64) != 0_i64) { 44 } else { 45 };
            }
            45 => {
                _pc = if (((v50.wrapping_sub(1_i64)) & 7_i64) != 0_i64) { 46 } else { 50 };
            }
            46 => {
                _pc = 47;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                let _ = (v52, 0_i64);
                v52 = (v52 as i64).wrapping_add(17_i64);
                v53 = (v53 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v53 != 0_i64) { 48 } else { 49 };
            }
            49 => {
                _pc = 50;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                let _ = (v52, 0_i64);
                let _ = ((v71.wrapping_add(0_i64)), v50);
                ptra = v51;
                let _ = ((v71.wrapping_add(1_i64)), v51);
                let _ = ((v71.wrapping_add(2_i64)), v50);
                v55 = malloc(&[(v50.wrapping_shl((7_i64 as u32)))]);
                _pc = if (v55 == 0_i64) { 52 } else { 54 };
            }
            52 => {
                _pc = 37;
            }
            53 => {
                _pc = 54;
            }
            54 => {
                v56 = 0_i64;
                na = (v55 as u64);
                v57 = v55;
                v58 = v5;
                _pc = 55;
            }
            55 => {
                v59 = (v56.wrapping_add(1_i64));
                let _ = sub_57bc40(&[(v72 as i64), v56, v58, v49, v71, (a5 as i64)]);
                let _ = ((v57.wrapping_add(7_i64)), (v79 as i64));
                let _ = ((v57.wrapping_add(6_i64)), (v78 as i64));
                let _ = ((v57.wrapping_add(5_i64)), (v77 as i64));
                let _ = ((v57.wrapping_add(4_i64)), (v76 as i64));
                v60 = ((v72 as i64) as i128);
                v61 = (_mm_loadu_si128(&[(v73 as i64)]) as i128);
                v62 = (_mm_loadu_si128(&[(v74 as i64)]) as i128);
                let _ = ((v57.wrapping_add(3_i64)), _mm_loadu_si128(&[(v75 as i64)]));
                let _ = ((v57.wrapping_add(2_i64)), (v62 as i64));
                let _ = ((v57.wrapping_add(1_i64)), (v61 as i64));
                let _ = (v57, (v60 as i64));
                v57 = (v57 as i64).wrapping_add(8_i64);
                v56 = v59;
                _pc = if (v50 != v59) { 55 } else { 56 };
            }
            56 => {
                let _ = (a1, v50);
                let _ = ((a1.wrapping_add(1_i64)), (na as i64));
                let _ = ((a1.wrapping_add(2_i64)), v50);
                let _ = free(&[ptra]);
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x57c430 | size=621B | source=crates/kr-airig/src/lib.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57c430(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: u64 = 0_u64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i32 = 0_i32;
    let mut v16: i8 = 0_i8;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i32 = 0_i32;
    let mut v2: i64 = 0_i64;
    let mut v21: u8 = 0_u8;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i64 = 0_i64;
    let mut v25: u64 = 0_u64;
    let mut v26: i64 = 0_i64;
    let mut v27: u64 = 0_u64;
    let mut v29: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v4: u64 = 0_u64;
    let mut v5: u64 = 0_u64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i32 = 0_i32;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57df90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v4 = ((a2.wrapping_add(16_i64)) as u64);
                v5 = ((32_i64.wrapping_mul((v4 as i64))) as u64);
                _pc = if (((32_i64.wrapping_mul((v4 as i64))) >= 9223372036854775801_i64) || (((v4 as i64).wrapping_shr((59_i64 as u32))) != 0_i64)) { 1 } else { 2 };
            }
            1 => {
                let _ = sub_16c9a0(&[a1, a2, (v4 as i64)]);
                _pc = 2;
            }
            2 => {
                _pc = if ((v5 as i64) == 0_i64) { 3 } else { 6 };
            }
            3 => {
                v9 = 8_i64;
                _pc = 4;
            }
            4 => {
                result = 0_i64;
                _pc = 17;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                v23 = ((a2.wrapping_add(16_i64)) as u64);
                v6 = a1;
                v22 = (a2.wrapping_add(8_i64));
                v7 = malloc(&[(v5 as i64)]);
                _pc = if (v7 == 0_i64) { 7 } else { 9 };
            }
            7 => {
                _pc = 38;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                v9 = v7;
                v4 = ((v23 as i64) as u64);
                a1 = v6;
                _pc = if ((v23 as i64) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 4;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v24 = v6;
                v10 = v22;
                v11 = ((v22.wrapping_add(8_i64)) as u64);
                v29 = (v22.wrapping_add(8_i64));
                v12 = 0_i64;
                v13 = 0_i64;
                v14 = (32_i64.wrapping_mul((v23 as i64)));
                _pc = 13;
            }
            13 => {
                _pc = if (2_i64 != 0_i64) { 14 } else { 50 };
            }
            14 => {
                _pc = if (v14 == v12) { 15 } else { 19 };
            }
            15 => {
                _pc = 16;
            }
            16 => {
                result = (v4 as i64);
                a1 = v24;
                _pc = 17;
            }
            17 => {
                let _ = (a1, result);
                let _ = ((a1.wrapping_add(1_i64)), v9);
                let _ = ((a1.wrapping_add(2_i64)), (v4 as i64));
                return result;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v16 = ((v10.wrapping_add(v12)) as i8);
                _pc = match (v16 as i64) {
                    0_i64 => 21, /* unrecovered variant at 0x57c430 */
                    1_i64 => 23, /* unrecovered variant at 0x57c430 */
                    2_i64 => 25, /* unrecovered variant at 0x57c430 */
                    3_i64 => 27, /* unrecovered variant at 0x57c430 */
                    4_i64 => 40, /* unrecovered variant at 0x57c430 */
                    5_i64 => 42, /* unrecovered variant at 0x57c430 */
                    _ => 49, /* unrecovered default arm at 0x57c430 */
                };
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = 32;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                v8 = ((v10.wrapping_add((v12.wrapping_add(1_i64)))) as i32);
                _pc = 32;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v3 = ((v10.wrapping_add((v12.wrapping_add(8_i64)))) as u64);
                v2 = (v10.wrapping_add((v12.wrapping_add(16_i64))));
                _pc = 32;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                v3 = ((v10.wrapping_add((v12.wrapping_add(24_i64)))) as u64);
                _pc = if ((v3 as i64) == 0_i64) { 28 } else { 30 };
            }
            28 => {
                v2 = 1_i64;
                v3 = (0_i64 as u64);
                v11 = (0_i64 as u64);
                _pc = 32;
            }
            29 => {
                _pc = 30;
            }
            30 => {
                v21 = ((v8 as i64) as u8);
                src = (v10.wrapping_add((v12.wrapping_add(16_i64))));
                v17 = malloc(&[(v3 as i64)]);
                _pc = if (v17 != 0_i64) { 31 } else { 37 };
            }
            31 => {
                v2 = v17;
                let _ = memcpy(&[v17, src, (v3 as i64)]);
                v11 = ((v3 as i64) as u64);
                v4 = ((v23 as i64) as u64);
                v14 = (32_i64.wrapping_mul((v23 as i64)));
                v10 = v22;
                v8 = ((v21 as i64) as i32);
                _pc = 32;
            }
            32 => {
                v13 = (v13 as i64).wrapping_add(1_i64) as i64;
                let _ = ((v9.wrapping_add(v12)), (v16 as i64));
                let _ = ((v9.wrapping_add((v12.wrapping_add(1_i64)))), (v8 as i64));
                let _ = ((v9.wrapping_add((v12.wrapping_add(8_i64)))), (v3 as i64));
                let _ = ((v9.wrapping_add((v12.wrapping_add(16_i64)))), v2);
                let _ = ((v9.wrapping_add((v12.wrapping_add(24_i64)))), (v11 as i64));
                v12 = (v12 as i64).wrapping_add(32_i64);
                _pc = if ((v4 as i64) == v13) { 33 } else { 35 };
            }
            33 => {
                _pc = 16;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                _pc = 13;
            }
            36 => {
                _pc = 37;
            }
            37 => {
                let _ = sub_16c973(&[1_i64, (v3 as i64)]);
                _pc = 38;
            }
            38 => {
                let _ = sub_16c973(&[8_i64, (32_i64.wrapping_mul((v23 as i64)))]);
                return sub_57c6a0(&[]);
            }
            39 => {
                _pc = 40;
            }
            40 => {
                v15 = ((v8 as i64) as i32);
                let _ = sub_57c430(&[(v25 as i64), (v29.wrapping_add(v12))]);
                v8 = ((v15 as i64) as i32);
                v10 = v22;
                v14 = (32_i64.wrapping_mul((v23 as i64)));
                v4 = ((v23 as i64) as u64);
                v3 = ((v25 as i64) as u64);
                v2 = v26;
                v11 = ((v27 as i64) as u64);
                _pc = 32;
            }
            41 => {
                _pc = 42;
            }
            42 => {
                _pc = if ((v10.wrapping_add((v12.wrapping_add(24_i64)))) != 0_i64) { 43 } else { 46 };
            }
            43 => {
                v18 = (v10.wrapping_add((v12.wrapping_add(8_i64))));
                _pc = if (v18 == 0_i64) { 44 } else { 45 };
            }
            44 => {
                let _ = sub_1726b0(&[0_i64]);
                _pc = 45;
            }
            45 => {
                v19 = ((v8 as i64) as i32);
                let _ = sub_57df90(&[(v25 as i64), v18, (v10.wrapping_add((v12.wrapping_add(16_i64))))]);
                v8 = ((v19 as i64) as i32);
                v10 = v22;
                v14 = (32_i64.wrapping_mul((v23 as i64)));
                v4 = ((v23 as i64) as u64);
                v3 = ((v25 as i64) as u64);
                v11 = ((v27 as i64) as u64);
                _pc = 47;
            }
            46 => {
                v11 = (0_i64 as u64);
                v3 = (0_i64 as u64);
                _pc = 47;
            }
            47 => {
                v2 = v26;
                _pc = 32;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                _pc = 13;
            }
            50 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x57c6a0 | size=133B | source=crates/kr-airig/src/lib.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_57c6a0(mut a1: i64) {
    let mut v2: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u32 = 0_u32;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57c6a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_57dbd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = (a1.wrapping_add(1_i64));
                v3 = (a1.wrapping_add(2_i64));
                _pc = if (v3 != 0_i64) { 1 } else { 14 };
            }
            1 => {
                v4 = (v2.wrapping_add(8_i64));
                _pc = 2;
            }
            2 => {
                v5 = ((v4.wrapping_sub(8_i64)) as u32);
                _pc = if ((v5 as i64) >= 3_i64) { 3 } else { 12 };
            }
            3 => {
                _pc = if ((v5 as i64) == 3_i64) { 4 } else { 7 };
            }
            4 => {
                _pc = if (v4 != 0_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = free(&[(v4.wrapping_add(1_i64))]);
                _pc = 6;
            }
            6 => {
                _pc = 11;
            }
            7 => {
                _pc = if ((v5 as i64) == 4_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = sub_57c6a0(&[v4]);
                _pc = 10;
            }
            9 => {
                let _ = sub_57dbd0(&[v4]);
                _pc = 10;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                v4 = (v4 as i64).wrapping_add(4_i64);
                v3 = (v3 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v3 != 0_i64) { 2 } else { 13 };
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = if (a1 != 0_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = free(&[v2]);
                _pc = 16;
            }
            16 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}
