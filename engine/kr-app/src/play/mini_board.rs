// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-app/src/play/mini_board.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// evidence=ida-playable | addr=0x5e6d90 | size=101B | source=crates/kr-app/src/play/mini_board.rs:24
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5e6d90(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    let mut v5: bool = false;
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e6e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_abbd30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = a1;
    v3 = ((a1.wrapping_add(16_i64)) as u64);
    if ((v3 as i64) >= 9223372036854775807_i64) {
        let _ = sub_172700(&[0_i64]);
    }
    let _ = ((v2.wrapping_add(2_i64)), ((v3 as i64).wrapping_add(1_i64)));
    if ((v2.wrapping_add(3_i64)) != -1_i64) {
        result = sub_abbd30(&[a2, (v2.wrapping_add(3_i64))]);
        let _ = (((v2.wrapping_add(2_i64)).wrapping_neg()).wrapping_neg());
        v5 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
        if (!((v5 as i64) != 0_i64)) {
            return result;
        }
        return sub_5e6e60(&[v2]);
    }
    result = sub_1314560(&[a2]);
    let _ = (((v2.wrapping_add(2_i64)).wrapping_neg()).wrapping_neg());
    v5 = ((if (0_i64 == 1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
    if ((v5 as i64) != 0_i64) {
        return sub_5e6e60(&[v2]);
    }
    return result;
    0_i64
}

// evidence=ida-playable | addr=0x5e6e00 | size=84B | source=crates/kr-app/src/play/mini_board.rs:24
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_5e6e00(mut a1: i64, mut a2: i64) -> i64 {
    let mut result: i64 = 0_i64;
    let mut v2: i64 = 0_i64;
    let mut v3: u64 = 0_u64;
    #[allow(non_snake_case)] let sub_1314560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172700 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_abbd30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    v2 = a1;
    v3 = ((a1.wrapping_add(16_i64)) as u64);
    if ((v3 as i64) >= 9223372036854775807_i64) {
        let _ = sub_172700(&[0_i64]);
    }
    let _ = ((v2.wrapping_add(16_i64)), ((v3 as i64).wrapping_add(1_i64)));
    if ((v2.wrapping_add(24_i64)) == -1_i64) {
        result = sub_1314560(&[a2]);
    } else {
        result = sub_abbd30(&[a2, (v2.wrapping_add(24_i64))]);
    }
    let _ = (((v2.wrapping_add(16_i64)).wrapping_neg()).wrapping_neg());
    return result;
    0_i64
}

// split-locals | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=224 | chunks=6
#[allow(dead_code)]
struct Locals8455B0 {
    a1: i64,
    n: i64,
    ptr: i64,
    s1: i64,
    s1a: i64,
    s1b: i64,
    s1c: i64,
    v1: i64,
    v10: i64,
    v100: i64,
    v101: i32,
    v102: i8,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v11: i64,
    v113: i8,
    v114: i64,
    v115: i32,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i32,
    v129: i8,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v135: i64,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i64,
    v15: i64,
    v16: i128,
    v17: i64,
    v18: i64,
    v19: i64,
    v2: i64,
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
    v30: u32,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i32,
    v45: i64,
    v46: i64,
    v47: bool,
    v48: i32,
    v49: i32,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i128,
    v58: i128,
    v59: i128,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: u64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: i64,
    v7: i64,
    v70: i32,
    v71: i8,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i64,
    v79: u64,
    v8: i8,
    v80: u64,
    v81: i64,
    v82: i32,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i8,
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
    v98: u64,
    v99: u64,
}

// split-helper 1/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part0(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e6e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613a90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846790 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // __m256i v124;
            l.v4 = (l.a1.wrapping_add(19272_i64));
            return Some(if ((l.v4 == 0_i64) || (({ let _ = ({ l.v5 = (l.a1.wrapping_add(19264_i64)); (l.v5 as i64) }); ({ let _ = ({ l.v6 = (176_i64.wrapping_mul(l.v4)); (l.v6 as i64) }); ((l.v5.wrapping_add((l.v6.wrapping_sub(8_i64)))) != 11_i64) }) }) || (bcmp(&[(l.v6.wrapping_add((l.v5.wrapping_sub(16_i64)))), 0_i64, 11_i64]) != 0_i64))) { 1 } else { 7 });
        }
        1 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1.wrapping_add(55640_i64)));
            let _ = (0_i64, (l.a1.wrapping_add(55624_i64)));
            let _ = ((l.a1.wrapping_add(55624_i64)), -1_i64);
            return Some(if ((0_i64.wrapping_add(0_i64)) != -1_i64) { 2 } else { 5 });
        }
        2 => {
            let _ = sub_609f90(&[0_i64]);
            l.v7 = (l.a1.wrapping_add(38424_i64));
            return Some(if ((l.v7.wrapping_add(16_i64)) != 0_i64) { 3 } else { 4 });
        }
        3 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(4);
        }
        4 => {
            let _ = ((l.v7.wrapping_add(16_i64)), -1_i64);
            let _ = sub_5e6e90(&[(l.v7.wrapping_add(24_i64))]);
            let _ = ((l.v7.wrapping_add(24_i64)), -1_i64);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v7.wrapping_add(16_i64))]); 0_i64 });
            return Some(5);
        }
        5 => {
            return None;
        }
        6 => {
            return Some(7);
        }
        7 => {
            l.v8 = ((l.a1.wrapping_add(26085_i64)) as i8);
            l.v9 = (l.a1.wrapping_add(35472_i64));
            l.v123 = (l.a1.wrapping_add(35480_i64));
            l.v10 = (l.a1.wrapping_add(35488_i64));
            l.s1 = (l.a1.wrapping_add(55624_i64));
            l.v117 = l.v9;
            return Some(if (l.s1 == -1_i64) { 8 } else { 17 });
        }
        8 => {
            return Some(if (l.v9 != -1_i64) { 9 } else { 11 });
        }
        9 => {
            return Some(29);
        }
        10 => {
            return Some(11);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(if ((l.a1.wrapping_add(55648_i64)) == (l.v8 as i64)) { 13 } else { 15 });
        }
        13 => {
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(29);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.v9 != -1_i64) && ((l.a1.wrapping_add(55640_i64)) == l.v10)) { 18 } else { 28 });
        }
        18 => {
            return Some(if (l.v10 == 0_i64) { 19 } else { 21 });
        }
        19 => {
            return Some(12);
        }
        20 => {
            return Some(21);
        }
        21 => {
            l.v1 = (l.a1.wrapping_add(55632_i64));
            l.v2 = (l.a1.wrapping_add(35488_i64));
            l.v11 = (l.a1.wrapping_add(35480_i64));
            return Some(22);
        }
        22 => {
            return Some(if (sub_846790(&[l.v1, l.v11]) != 0_i64) { 23 } else { 27 });
        }
        23 => {
            l.v11 = (l.v11 as i64).wrapping_add(40_i64);
            l.v1 = (l.v1 as i64).wrapping_add(40_i64);
            return Some(if (((l.v2.wrapping_neg()).wrapping_neg()) == 0_i64) { 24 } else { 26 });
        }
        24 => {
            return Some(12);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(22);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v12 = l.v117;
            l.v113 = ((l.v8 as i64) as i8);
            return Some(if (l.v117 == -1_i64) { 30 } else { 31 });
        }
        30 => {
            l.v17 = -1_i64;
            return Some(43);
        }
        31 => {
            return Some(if (l.v10 != 0_i64) { 32 } else { 41 });
        }
        32 => {
            l.v13 = (40_i64.wrapping_mul(l.v10));
            l.v14 = malloc(&[(40_i64.wrapping_mul(l.v10))]);
            return Some(if (l.v14 == 0_i64) { 33 } else { 35 });
        }
        33 => {
            return Some(173);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v1 = l.v14;
            l.v15 = 0_i64;
            l.v114 = l.v10;
            return Some(36);
        }
        36 => {
            return Some(if (l.v13 == l.v15) { 37 } else { 39 });
        }
        37 => {
            return Some(40);
        }
        38 => {
            return Some(39);
        }
        39 => {
            let _ = sub_613a90(&[0_i64, (l.v123.wrapping_add(l.v15))]);
            let _ = ((l.v1.wrapping_add((l.v15.wrapping_add(32_i64)))), l.v125);
            l.v16 = (0_i64 as i128);
            let _ = ((l.v1.wrapping_add((l.v15.wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v1.wrapping_add(l.v15)), (l.v16 as i64));
            l.v15 = (l.v15 as i64).wrapping_add(40_i64);
            l.v10 = (l.v10 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v10 != 0_i64) { 36 } else { 40 });
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part1(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_609f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | ((l.v114 as u32) as i64)));
            l.v17 = l.v114;
            l.v12 = l.v117;
            return Some(42);
        }
        41 => {
            l.v1 = 8_i64;
            l.v17 = 0_i64;
            return Some(42);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(if (l.s1 != -1_i64) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_609f90(&[(l.a1.wrapping_add(55624_i64))]);
            return Some(45);
        }
        45 => {
            let _ = ((l.a1.wrapping_add(55624_i64)), l.v17);
            let _ = ((l.a1.wrapping_add(55632_i64)), l.v1);
            let _ = ((l.a1.wrapping_add(55640_i64)), l.v17);
            let _ = ((l.a1.wrapping_add(55648_i64)), (l.v8 as i64));
            l.v18 = (l.a1.wrapping_add(25512_i64));
            l.v131 = (l.a1.wrapping_add(25504_i64));
            l.v132 = l.v18;
            let _ = l.v133;
            return Some(if (((l.a1.wrapping_add(23824_i64)) != 5_i64) || (({ l.v19 = (l.a1.wrapping_add(23832_i64)); (l.v19 as i64) }) == 0_i64)) { 46 } else { 48 });
        }
        46 => {
            l.v29 = -1_i64;
            l.s1 = -1_i64;
            return Some(117);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v115 = (l.v10 as i32);
            l.v118 = (l.a1.wrapping_add(23840_i64));
            return Some(49);
        }
        49 => {
            l.v20 = (l.v19.wrapping_add(180_i64));
            l.s1a = l.v19;
            l.ptr = (l.v19.wrapping_add(313_i64));
            l.v21 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.ptr))));
            l.v22 = -1_i64;
            return Some(50);
        }
        50 => {
            return Some(if (l.v21 == 0_i64) { 51 } else { 57 });
        }
        51 => {
            l.v22 = l.ptr;
            return Some(52);
        }
        52 => {
            return Some(if (l.v118 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(90);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as i64;
            l.v19 = (l.s1a.wrapping_add(((4_i64.wrapping_mul(l.v22)).wrapping_add(316_i64))));
            return Some(49);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v23 = (l.v20.wrapping_add(12_i64));
            l.v24 = ((l.v20.wrapping_add(2_i64)) as u64);
            l.v25 = (((l.v24 as i64).wrapping_sub(11_i64)) as u64);
            return Some(if ((l.v24 as i64) >= 11_i64) { 58 } else { 59 });
        }
        58 => {
            l.v24 = (11_i64 as u64);
            return Some(59);
        }
        59 => {
            l.v26 = ((l.v25 as i64).wrapping_neg());
            l.v27 = (memcmp(&[0_i64, (l.v20.wrapping_add(1_i64)), (l.v24 as i64)]) as i32);
            return Some(if ((l.v27 as i64) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            l.v26 = (l.v27 as i64);
            return Some(61);
        }
        61 => {
            l.v28 = (((if (l.v26 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v26 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v22 = (l.v22 as i64).wrapping_add(1_i64) as i64;
            l.v21 = (l.v21 as i64).wrapping_sub(24_i64);
            l.v20 = l.v23;
            return Some(if ((l.v28 as i64) == 1_i64) { 50 } else { 62 });
        }
        62 => {
            return Some(if ((l.v28 as i64) != 0_i64) { 63 } else { 65 });
        }
        63 => {
            return Some(52);
        }
        64 => {
            return Some(65);
        }
        65 => {
            l.v60 = (16_i64.wrapping_mul(l.v22));
            l.v29 = -1_i64;
            return Some(if ((((l.s1a.wrapping_add(l.v60)) as u8) as i64) != 5_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(91);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v61 = (l.s1a.wrapping_add(l.v60));
            l.v62 = (l.s1a.wrapping_add((l.v60.wrapping_add(4_i64))));
            return Some(if (l.v62 == 0_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(91);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.s1b = (l.n.wrapping_add(0_i64));
            l.v63 = ((l.n.wrapping_add(1_i64)) as u64);
            l.v118 = (l.v61.wrapping_add(2_i64));
            return Some(72);
        }
        72 => {
            l.v64 = (l.v62.wrapping_add(360_i64));
            l.ptr = l.v62;
            l.v120 = (l.v62.wrapping_add(626_i64));
            l.v65 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v120))));
            l.v66 = -1_i64;
            return Some(73);
        }
        73 => {
            return Some(if (l.v65 == 0_i64) { 74 } else { 80 });
        }
        74 => {
            l.v66 = l.v120;
            return Some(75);
        }
        75 => {
            return Some(if (l.v118 == 0_i64) { 76 } else { 78 });
        }
        76 => {
            return Some(90);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v118 = (l.v118 as i64).wrapping_sub(1_i64) as i64;
            l.v62 = (l.ptr.wrapping_add(((8_i64.wrapping_mul(l.v66)).wrapping_add(632_i64))));
            return Some(72);
        }
        79 => {
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part2(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            l.v67 = (l.v64.wrapping_add(24_i64));
            l.v68 = ((l.v64.wrapping_add(16_i64)) as u64);
            l.v69 = ((l.v63 as i64).wrapping_sub((l.v68 as i64)));
            return Some(if ((l.v63 as i64) < (l.v68 as i64)) { 81 } else { 82 });
        }
        81 => {
            l.v68 = ((l.v63 as i64) as u64);
            return Some(82);
        }
        82 => {
            l.v70 = (memcmp(&[l.s1b, (l.v64.wrapping_add(8_i64)), (l.v68 as i64)]) as i32);
            return Some(if ((l.v70 as i64) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            l.v69 = (l.v70 as i64);
            return Some(84);
        }
        84 => {
            l.v71 = (((if (l.v69 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v69 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v66 = (l.v66 as i64).wrapping_add(1_i64) as i64;
            l.v65 = (l.v65 as i64).wrapping_sub(24_i64);
            l.v64 = l.v67;
            return Some(if ((l.v71 as i64) == 1_i64) { 73 } else { 85 });
        }
        85 => {
            return Some(if ((l.v71 as i64) != 0_i64) { 86 } else { 88 });
        }
        86 => {
            return Some(75);
        }
        87 => {
            return Some(88);
        }
        88 => {
            l.v72 = (32_i64.wrapping_mul(l.v66));
            return Some(if ((l.ptr.wrapping_add(l.v72)) != 5_i64) { 89 } else { 94 });
        }
        89 => {
            return Some(90);
        }
        90 => {
            l.v29 = -1_i64;
            return Some(91);
        }
        91 => {
            l.s1 = -1_i64;
            return Some(92);
        }
        92 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            l.v12 = l.v117;
            return Some(117);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v73 = (l.v72.wrapping_add(l.ptr));
            l.v74 = (l.v72.wrapping_add((l.ptr.wrapping_add(8_i64))));
            l.ptr = (l.ptr as i64).wrapping_add(l.v72);
            return Some(if (l.v74 != 0_i64) { 95 } else { 186 });
        }
        95 => {
            l.v119 = (l.v73.wrapping_add(16_i64));
            return Some(96);
        }
        96 => {
            return Some(if (2_i64 != 0_i64) { 97 } else { 185 });
        }
        97 => {
            l.v75 = (l.v74.wrapping_add(360_i64));
            l.s1 = l.v74;
            l.v121 = (l.v74.wrapping_add(626_i64));
            l.v76 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v121))));
            l.v77 = -1_i64;
            return Some(98);
        }
        98 => {
            return Some(if (l.v76 == 0_i64) { 99 } else { 101 });
        }
        99 => {
            l.v77 = l.v121;
            return Some(180);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.v78 = (l.v75.wrapping_add(24_i64));
            l.v79 = ((l.v75.wrapping_add(16_i64)) as u64);
            l.v80 = (((l.v79 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v79 as i64) >= 4_i64) { 102 } else { 103 });
        }
        102 => {
            l.v79 = (4_i64 as u64);
            return Some(103);
        }
        103 => {
            l.v81 = ((l.v80 as i64).wrapping_neg());
            l.v82 = (memcmp(&[0_i64, (l.v75.wrapping_add(8_i64)), (l.v79 as i64)]) as i32);
            return Some(if ((l.v82 as i64) != 0_i64) { 104 } else { 105 });
        }
        104 => {
            l.v81 = (l.v82 as i64);
            return Some(105);
        }
        105 => {
            l.v86 = (((if (l.v81 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v81 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v77 = (l.v77 as i64).wrapping_add(1_i64) as i64;
            l.v76 = (l.v76 as i64).wrapping_sub(24_i64);
            l.v75 = l.v78;
            return Some(if ((l.v86 as i64) == 1_i64) { 98 } else { 106 });
        }
        106 => {
            return Some(if ((l.v86 as i64) == 0_i64) { 107 } else { 179 });
        }
        107 => {
            l.v87 = (32_i64.wrapping_mul(l.v77));
            l.v88 = -1_i64;
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            return Some(if ((l.s1.wrapping_add(l.v87)) == 3_i64) { 108 } else { 177 });
        }
        108 => {
            l.v89 = (l.v87.wrapping_add(l.s1));
            l.v2 = (l.v87.wrapping_add((l.s1.wrapping_add(24_i64))));
            return Some(if (l.v2 < 0_i64) { 109 } else { 111 });
        }
        109 => {
            return Some(215);
        }
        110 => {
            return Some(111);
        }
        111 => {
            return Some(if (l.v2 != 0_i64) { 112 } else { 176 });
        }
        112 => {
            l.v90 = (l.v89.wrapping_add(16_i64));
            l.v91 = sub_308640(&[(l.v89.wrapping_add(24_i64)), 1_i64]);
            return Some(if (l.v91 != 0_i64) { 113 } else { 174 });
        }
        113 => {
            l.v118 = l.v91;
            let _ = memcpy(&[l.v91, l.v90, l.v2]);
            l.v92 = l.ptr;
            return Some(if (l.ptr == 5_i64) { 114 } else { 116 });
        }
        114 => {
            l.v29 = l.v2;
            return Some(189);
        }
        115 => {
            return Some(116);
        }
        116 => {
            l.s1 = -1_i64;
            l.v120 = l.v2;
            l.v29 = l.v2;
            l.v12 = l.v117;
            return Some(117);
        }
        117 => {
            return Some(if (({ let _ = l.v131; 0_i64 }) == 0_i64) { 118 } else { 120 });
        }
        118 => {
            l.v39 = -1_i64;
            return Some(136);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part3(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __PAIR64__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_adb2a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v32 = (l.a1.wrapping_add(23920_i64));
            return Some(if (l.v32 == 0_i64) { 121 } else { 126 });
        }
        121 => {
            l.v31 = 8_i64;
            l.v39 = 0_i64;
            return Some(if (l.v12 != -1_i64) { 122 } else { 124 });
        }
        122 => {
            return Some(138);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(158);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v33 = l.v29;
            l.v2 = (l.a1.wrapping_add(23912_i64));
            l.v34 = (l.a1.wrapping_add(23920_i64));
            l.v13 = (32_i64.wrapping_mul(l.v32));
            l.v35 = malloc(&[(32_i64.wrapping_mul(l.v32))]);
            return Some(if (l.v35 != 0_i64) { 127 } else { 172 });
        }
        127 => {
            l.v31 = l.v35;
            l.v36 = (l.v35.wrapping_add(24_i64));
            l.v37 = (l.v2.wrapping_add(296_i64));
            l.v30 = (0_i64 as u32);
            l.v38 = 0_i64;
            l.v12 = l.v117;
            l.v39 = l.v34;
            l.v29 = l.v33;
            return Some(128);
        }
        128 => {
            l.v40 = l.v37;
            return Some(if ((l.v37.wrapping_sub(2_i64)) == -1_i64) { 129 } else { 130 });
        }
        129 => {
            l.v40 = 0_i64;
            return Some(130);
        }
        130 => {
            l.v41 = 1_i64;
            l.v42 = (l.v37.wrapping_sub(1_i64));
            return Some(if ((l.v37.wrapping_sub(2_i64)) == -1_i64) { 131 } else { 132 });
        }
        131 => {
            l.v42 = 1_i64;
            return Some(132);
        }
        132 => {
            l.v43 = 0_i64;
            return Some(if ((l.v37.wrapping_sub(5_i64)) != -1_i64) { 133 } else { 134 });
        }
        133 => {
            l.v41 = (l.v37.wrapping_sub(4_i64));
            l.v43 = (l.v37.wrapping_sub(3_i64));
            return Some(134);
        }
        134 => {
            let _ = ((l.v36.wrapping_sub(3_i64)), l.v42);
            let _ = ((l.v36.wrapping_sub(2_i64)), l.v40);
            let _ = ((l.v36.wrapping_sub(1_i64)), l.v41);
            let _ = (l.v36, l.v43);
            l.v38 = (l.v38 as i64).wrapping_add(1_i64) as i64;
            l.v36 = (l.v36 as i64).wrapping_add(4_i64);
            l.v37 = (l.v37 as i64).wrapping_add(42_i64);
            return Some(if (l.v39 != l.v38) { 128 } else { 135 });
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(if (l.v12 != -1_i64) { 137 } else { 157 });
        }
        137 => {
            return Some(138);
        }
        138 => {
            l.v44 = (0_i64 as i32);
            return Some(if ((l.a1.wrapping_add(42672_i64)) == 1_i64) { 139 } else { 146 });
        }
        139 => {
            l.v30 = ((l.a1.wrapping_add(42676_i64)) as u32);
            l.v45 = (l.a1.wrapping_add(42656_i64));
            l.v46 = (4616_i64.wrapping_mul((l.a1.wrapping_add(42664_i64))));
            return Some(140);
        }
        140 => {
            return Some(if (l.v46 != 0_i64) { 141 } else { 145 });
        }
        141 => {
            l.v46 = (l.v46 as i64).wrapping_sub(4616_i64);
            l.v47 = ((if ((l.v45.wrapping_add(4528_i64)) == (l.v30 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v45 = (l.v45 as i64).wrapping_add(4616_i64);
            return Some(if ((l.v47 as i64) != 0_i64) { 142 } else { 144 });
        }
        142 => {
            l.v44 = (1_i64 as i32);
            return Some(145);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(140);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v48 = ((l.a1.wrapping_add(43688_i64)) as i32);
            l.v49 = (0_i64 as i32);
            l.v50 = l.v29;
            l.v51 = l.v118;
            return Some(if (l.v29 == -1_i64) { 147 } else { 148 });
        }
        147 => {
            l.v51 = 0_i64;
            return Some(148);
        }
        148 => {
            l.v52 = l.ptr;
            return Some(if (l.s1 == -1_i64) { 149 } else { 150 });
        }
        149 => {
            l.v52 = 0_i64;
            return Some(150);
        }
        150 => {
            let _ = ((0_i64.wrapping_add(0_i64)), __PAIR64__(&[(l.v30 as i64), (l.v44 as i64)]));
            l.v128 = ((l.v48 as i64) as i32);
            let _ = ((0_i64.wrapping_add(1_i64)), l.n);
            let _ = ((0_i64.wrapping_add(3_i64)), l.v51);
            l.v125 = l.v120;
            l.v126 = l.v52;
            l.v127 = l.s1;
            l.v129 = ((l.v113 as i64) as i8);
            l.v53 = l.v31;
            return Some(if (l.v39 != -1_i64) { 151 } else { 152 });
        }
        151 => {
            l.v49 = (l.v31 as i32);
            return Some(152);
        }
        152 => {
            l.v54 = l.v39;
            let _ = sub_adb2a0(&[l.v135, (l.a1.wrapping_add(38448_i64)), l.v123, l.v10, 0_i64, (l.v49 as i64), l.v39, 1_i64]);
            l.v55 = l.v135;
            l.v56 = (l.a1.wrapping_add(38424_i64));
            return Some(if ((l.v56.wrapping_add(16_i64)) == 0_i64) { 153 } else { 155 });
        }
        153 => {
            return Some(160);
        }
        154 => {
            return Some(155);
        }
        155 => {
            return Some(171);
        }
        156 => {
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v50 = l.v29;
            l.v53 = l.v31;
            l.v54 = l.v39;
            l.v55 = -1_i64;
            l.v56 = (l.a1.wrapping_add(38424_i64));
            return Some(if ((l.v56.wrapping_add(16_i64)) == 0_i64) { 159 } else { 170 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part4(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __writefsbyte = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1726d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e6e90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = ((l.v56.wrapping_add(16_i64)), -1_i64);
            let _ = sub_5e6e90(&[(l.v56.wrapping_add(24_i64))]);
            let _ = ((l.v56.wrapping_add(24_i64)), l.v55);
            l.v57 = ((l.v137 as i64) as i128);
            l.v58 = ((l.v138 as i64) as i128);
            l.v59 = ((l.v139 as i64) as i128);
            let _ = ((l.v56.wrapping_add(32_i64)), (l.v136 as i64));
            let _ = ((l.v56.wrapping_add(48_i64)), (l.v57 as i64));
            let _ = ((l.v56.wrapping_add(64_i64)), (l.v58 as i64));
            let _ = ((l.v56.wrapping_add(80_i64)), (l.v59 as i64));
            let _ = ((l.v56.wrapping_add(96_i64)), l.v140);
            let _ = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v56.wrapping_add(16_i64))]); 0_i64 });
            let _ = __writefsbyte(&[4294965384_i64, 1_i64]);
            return Some(if ((l.v54.wrapping_sub(1_i64)) <= -3_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = free(&[l.v53]);
            return Some(162);
        }
        162 => {
            return Some(if (l.s1 > 0_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = free(&[l.ptr]);
            return Some(164);
        }
        164 => {
            return Some(if (l.v50 > 0_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = free(&[l.v118]);
            return Some(166);
        }
        166 => {
            return Some(if (l.v133 != 0_i64) { 167 } else { 168 });
        }
        167 => {
            let _ = free(&[(l.n.wrapping_add(0_i64))]);
            return Some(168);
        }
        168 => {
            return None;
        }
        169 => {
            return Some(170);
        }
        170 => {
            return Some(171);
        }
        171 => {
            let _ = sub_1726d0(&[0_i64]);
            return Some(172);
        }
        172 => {
            return Some(173);
        }
        173 => {
            let _ = sub_16c973(&[8_i64, l.v13]);
            return Some(174);
        }
        174 => {
            let _ = sub_16c973(&[1_i64, l.v2]);
            return Some(223);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v88 = 0_i64;
            return Some(177);
        }
        177 => {
            return Some(188);
        }
        178 => {
            return Some(179);
        }
        179 => {
            return Some(180);
        }
        180 => {
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            return Some(if (l.v119 != 0_i64) { 181 } else { 183 });
        }
        181 => {
            l.v119 = (l.v119 as i64).wrapping_sub(1_i64) as i64;
            l.v74 = (l.s1.wrapping_add(((8_i64.wrapping_mul(l.v77)).wrapping_add(632_i64))));
            return Some(96);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(185);
        }
        184 => {
            return Some(96);
        }
        185 => {
            l.v88 = -1_i64;
            return Some(187);
        }
        186 => {
            l.v88 = -1_i64;
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            return Some(187);
        }
        187 => {
            return Some(188);
        }
        188 => {
            l.v118 = (0_i64.wrapping_add(1_i64));
            l.v2 = 0_i64;
            l.v29 = l.v88;
            l.v92 = l.ptr;
            return Some(189);
        }
        189 => {
            l.v93 = (l.v92.wrapping_add(8_i64));
            l.v120 = l.v2;
            return Some(if (l.v93 == 0_i64) { 190 } else { 192 });
        }
        190 => {
            l.s1 = -1_i64;
            l.v12 = l.v117;
            return Some(117);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v122 = l.v29;
            l.ptr = (l.v92.wrapping_add(16_i64));
            return Some(193);
        }
        193 => {
            l.v94 = (l.v93.wrapping_add(180_i64));
            l.s1c = l.v93;
            l.v130 = (l.v93.wrapping_add(313_i64));
            l.v95 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v130))));
            l.v96 = -1_i64;
            return Some(194);
        }
        194 => {
            return Some(if (l.v95 == 0_i64) { 195 } else { 201 });
        }
        195 => {
            l.v96 = l.v130;
            return Some(196);
        }
        196 => {
            l.v29 = l.v122;
            return Some(if (l.ptr == 0_i64) { 197 } else { 199 });
        }
        197 => {
            return Some(211);
        }
        198 => {
            return Some(199);
        }
        199 => {
            l.ptr = (l.ptr as i64).wrapping_sub(1_i64) as i64;
            l.v93 = (l.s1c.wrapping_add(((4_i64.wrapping_mul(l.v96)).wrapping_add(316_i64))));
            return Some(193);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0x8455b0 | source=crates/kr-app/src/play/mini_board.rs:65 | blocks=200..224
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_8455b0_part5(l: &mut Locals8455B0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_308640 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_846070 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v97 = (l.v94.wrapping_add(12_i64));
            l.v98 = ((l.v94.wrapping_add(2_i64)) as u64);
            l.v99 = (((l.v98 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v98 as i64) >= 5_i64) { 202 } else { 203 });
        }
        202 => {
            l.v98 = (5_i64 as u64);
            return Some(203);
        }
        203 => {
            l.v100 = ((l.v99 as i64).wrapping_neg());
            l.v101 = (memcmp(&[0_i64, (l.v94.wrapping_add(1_i64)), (l.v98 as i64)]) as i32);
            return Some(if ((l.v101 as i64) != 0_i64) { 204 } else { 205 });
        }
        204 => {
            l.v100 = (l.v101 as i64);
            return Some(205);
        }
        205 => {
            l.v102 = (((if (l.v100 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v100 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v96 = (l.v96 as i64).wrapping_add(1_i64) as i64;
            l.v95 = (l.v95 as i64).wrapping_sub(24_i64);
            l.v94 = l.v97;
            return Some(if ((l.v102 as i64) == 1_i64) { 194 } else { 206 });
        }
        206 => {
            return Some(if ((l.v102 as i64) != 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(196);
        }
        208 => {
            return Some(209);
        }
        209 => {
            l.v103 = (16_i64.wrapping_mul(l.v96));
            l.v29 = l.v122;
            return Some(if ((((l.s1c.wrapping_add(l.v103)) as u8) as i64) != 3_i64) { 210 } else { 213 });
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.s1 = -1_i64;
            return Some(92);
        }
        212 => {
            return Some(213);
        }
        213 => {
            l.v104 = (l.s1c.wrapping_add(l.v103));
            l.v105 = (l.s1c.wrapping_add((l.v103.wrapping_add(12_i64))));
            l.s1 = l.v105;
            l.v12 = l.v117;
            return Some(if (l.v105 < 0_i64) { 214 } else { 216 });
        }
        214 => {
            return Some(215);
        }
        215 => {
            let _ = sub_16c9a0(&[l.v84, l.v85, l.v83]);
            return Some(216);
        }
        216 => {
            return Some(if (l.v105 == 0_i64) { 217 } else { 219 });
        }
        217 => {
            l.ptr = 1_i64;
            l.s1 = 0_i64;
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            return Some(117);
        }
        218 => {
            return Some(219);
        }
        219 => {
            l.v106 = (l.v104.wrapping_add(2_i64));
            l.v107 = sub_308640(&[l.v105, 1_i64]);
            l.v10 = (((((l.v10 as i64) >> 32) << 32) | (((l.v115 as i64) as u32) as i64)));
            return Some(if (l.v107 != 0_i64) { 220 } else { 222 });
        }
        220 => {
            l.ptr = l.v107;
            let _ = memcpy(&[l.v107, l.v106, l.s1]);
            return Some(117);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            let _ = sub_16c973(&[1_i64, l.s1]);
            let _ = sub_846070(&[l.v108]);
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x8455b0 | size=2750B | source=crates/kr-app/src/play/mini_board.rs:65
// attributed_module=kr_app::play::mini_board | attr_crate=kr-app | attr_source=crates/kr-app/src/play/mini_board.rs:41 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_8455b0(mut a1: i64) {
    let mut l = Locals8455B0 {
        a1,
        n: 0_i64,
        ptr: 0_i64,
        s1: 0_i64,
        s1a: 0_i64,
        s1b: 0_i64,
        s1c: 0_i64,
        v1: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i32,
        v102: 0_i8,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v113: 0_i8,
        v114: 0_i64,
        v115: 0_i32,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i32,
        v129: 0_i8,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v15: 0_i64,
        v16: 0_i128,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v2: 0_i64,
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
        v30: 0_u32,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i32,
        v45: 0_i64,
        v46: 0_i64,
        v47: false,
        v48: 0_i32,
        v49: 0_i32,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i128,
        v58: 0_i128,
        v59: 0_i128,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_u64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i32,
        v71: 0_i8,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_u64,
        v8: 0_i8,
        v80: 0_u64,
        v81: 0_i64,
        v82: 0_i32,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i8,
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
        v98: 0_u64,
        v99: 0_u64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_8455b0_part0(&mut l, _pc),
            1 => sub_8455b0_part1(&mut l, _pc),
            2 => sub_8455b0_part2(&mut l, _pc),
            3 => sub_8455b0_part3(&mut l, _pc),
            4 => sub_8455b0_part4(&mut l, _pc),
            5 => sub_8455b0_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
}
