// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-net/src/http.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=172 | chunks=5
#[allow(dead_code)]
struct LocalsEAB86D {
    a1: i64,
    a2: i64,
    a3: i64,
    result: i8,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: u64,
    v103: i64,
    v104: i64,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: u64,
    v109: i64,
    v11: i64,
    v110: i128,
    v112: i8,
    v114: i8,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i128,
    v124: i64,
    v125: i64,
    v128: i128,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i128,
    v137: i64,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i128,
    v141: i64,
    v142: i128,
    v143: i64,
    v144: i128,
    v15: bool,
    v16: i64,
    v17: i64,
    v18: i128,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i128,
    v27: i128,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: i8,
    v36: i8,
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
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i32,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: f64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: u64,
    v85: i64,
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
    v95: bool,
    v96: f64,
    v97: i64,
    v98: u64,
    v99: i8,
    _ret: i8,
}

// split-helper 1/5 | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eab86d_part0(l: &mut LocalsEAB86D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v111;
            l.v4 = l.a2;
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 0_i64) { 1 } else { 49 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v5 = (l.a2.wrapping_add(280_i64));
            l.v6 = (l.a2.wrapping_add(280_i64));
            l.v7 = (l.a2.wrapping_add(72_i64));
            l.v133 = (l.a2.wrapping_add(72_i64));
            l.v134 = (l.a2.wrapping_add(280_i64));
            return Some(match l.v6 {
                0_i64 => 5, /* unrecovered variant at 0xeab86d */
                1_i64 => 7, /* unrecovered variant at 0xeab86d */
                2_i64 => 8, /* unrecovered variant at 0xeab86d */
                3_i64 => 10, /* unrecovered variant at 0xeab86d */
                4_i64 => 22, /* unrecovered variant at 0xeab86d */
                _ => 47, /* unrecovered default arm at 0xeab86d */
            });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v8 = ((l.a2.wrapping_add(144_i64)) as u64);
            l.v9 = (l.a2.wrapping_add(152_i64));
            l.v10 = (l.a2.wrapping_add(160_i64));
            l.v11 = (l.a2.wrapping_add(72_i64));
            return Some(50);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = BUG(&[]);
            return Some(10);
        }
        10 => {
            l.v120 = (l.a2.wrapping_add(288_i64));
            l.v118 = (l.a2.wrapping_add(441_i64));
            return Some(if ((l.a2.wrapping_add(441_i64)) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v18 = (_mm_loadu_si128(&[(l.a2.wrapping_add(312_i64))]) as i128);
            l.v16 = (l.a2.wrapping_add(328_i64));
            l.v17 = (l.a2.wrapping_add(336_i64));
            l.v114 = ((l.a2.wrapping_add(440_i64)) as i8);
            return Some(51);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.a2.wrapping_add(441_i64)) != 3_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(15);
        }
        15 => {
            l.v41 = (l.a2.wrapping_add(432_i64));
            l.v42 = (l.a2.wrapping_add(400_i64));
            return Some(if ((l.a2.wrapping_add(432_i64)) == 0_i64) { 16 } else { 18 });
        }
        16 => {
            l.v40 = l.a2;
            return Some(77);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if ((l.a2.wrapping_add(432_i64)) != 3_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(20);
        }
        20 => {
            l.v45 = (l.a2.wrapping_add(416_i64));
            l.v47 = (l.a2.wrapping_add(424_i64));
            return Some(47);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v49 = (l.a2.wrapping_add(2032_i64));
            l.v50 = (l.v4.wrapping_add(288_i64));
            return Some(if ((l.v4.wrapping_add(2032_i64)) == 0_i64) { 23 } else { 25 });
        }
        23 => {
            return Some(106);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(if ((l.v4.wrapping_add(2032_i64)) != 3_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(27);
        }
        27 => {
            l.v51 = (l.v4.wrapping_add(504_i64));
            l.v52 = (l.v4.wrapping_add(352_i64));
            l.v132 = (l.v4.wrapping_add(288_i64));
            l.v131 = (l.v4.wrapping_add(2032_i64));
            l.v130 = (l.v4.wrapping_add(504_i64));
            return Some(match l.v51 {
                0_i64 => 29, /* unrecovered variant at 0xeab86d */
                1_i64 => 31, /* unrecovered variant at 0xeab86d */
                2_i64 => 32, /* unrecovered variant at 0xeab86d */
                3_i64 => 34, /* unrecovered variant at 0xeab86d */
                4_i64 => 41, /* unrecovered variant at 0xeab86d */
                _ => 45, /* unrecovered default arm at 0xeab86d */
            });
        }
        28 => {
            return Some(29);
        }
        29 => {
            l.v53 = (l.v4.wrapping_add(376_i64));
            l.v54 = (l.v4.wrapping_add(384_i64));
            l.v55 = (l.v4.wrapping_add(392_i64));
            l.v56 = (l.v4.wrapping_add(400_i64));
            l.v57 = (l.v4.wrapping_add(408_i64));
            l.v58 = ((l.v4.wrapping_add(496_i64)) as i32);
            l.v59 = (l.v4.wrapping_add(416_i64));
            return Some(107);
        }
        30 => {
            return Some(31);
        }
        31 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(32);
        }
        32 => {
            return Some(9);
        }
        33 => {
            return Some(34);
        }
        34 => {
            l.v117 = (l.v4.wrapping_add(352_i64));
            l.v76 = (l.v4.wrapping_add(2024_i64));
            l.v77 = (l.v4.wrapping_add(512_i64));
            return Some(if ((l.v4.wrapping_add(2024_i64)) != 0_i64) { 35 } else { 39 });
        }
        35 => {
            l.v119 = (l.v4.wrapping_add(2024_i64));
            l.v115 = (l.v4.wrapping_add(512_i64));
            return Some(if ((l.v4.wrapping_add(2024_i64)) != 3_i64) { 36 } else { 37 });
        }
        36 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(37);
        }
        37 => {
            return Some(119);
        }
        38 => {
            return Some(39);
        }
        39 => {
            l.v79 = (l.v4.wrapping_add(536_i64));
            l.v80 = (l.v4.wrapping_add(544_i64));
            l.v81 = (l.v4.wrapping_add(552_i64));
            l.v82 = l.v4;
            l.v83 = (l.v4.wrapping_add(560_i64));
            l.v84 = ((l.v82.wrapping_add(568_i64)) as u64);
            return Some(45);
        }
        _ => None,
    }
}

// split-helper 2/5 | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eab86d_part1(l: &mut LocalsEAB86D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_162a2e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a07e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b49f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4d320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5592 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea90c1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9142 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0d84 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            l.v117 = (l.v4.wrapping_add(352_i64));
            l.v74 = (l.v4.wrapping_add(680_i64));
            l.v75 = (l.v4.wrapping_add(568_i64));
            return Some(if ((l.v4.wrapping_add(680_i64)) != 0_i64) { 42 } else { 43 });
        }
        42 => {
            let _ = JUMPOUT(&[15385433_i64]);
            return Some(43);
        }
        43 => {
            l.v78 = (l.v75 as f64);
            return Some(139);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(110);
        }
        46 => {
            return Some(47);
        }
        47 => {
            return Some(79);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v8 = ((l.a2.wrapping_add(48_i64)) as u64);
            l.v9 = (l.a2.wrapping_add(56_i64));
            l.v10 = (l.a2.wrapping_add(64_i64));
            l.v11 = (l.a2.wrapping_add(72_i64));
            let _ = ((l.v4.wrapping_add(72_i64)), l.v4);
            let _ = ((l.v4.wrapping_add(88_i64)), (l.v4.wrapping_add(16_i64)));
            let _ = ((l.v4.wrapping_add(96_i64)), -1_i64);
            let _ = ((l.v4.wrapping_add(120_i64)), (l.v4.wrapping_add(24_i64)));
            let _ = ((l.v4.wrapping_add(136_i64)), (l.v4.wrapping_add(40_i64)));
            let _ = ((l.v4.wrapping_add(144_i64)), (l.v8 as i64));
            let _ = ((l.v4.wrapping_add(152_i64)), l.v9);
            let _ = ((l.v4.wrapping_add(160_i64)), l.v10);
            l.v134 = (l.v4.wrapping_add(280_i64));
            let _ = ((l.v4.wrapping_add(280_i64)), 0_i64);
            return Some(50);
        }
        50 => {
            let _ = ((l.v4.wrapping_add(281_i64)), 1_i64);
            l.v12 = ((l.v4.wrapping_add(168_i64)) as u64);
            let _ = ((l.v4.wrapping_add(168_i64)), (l.v4.wrapping_add(120_i64)));
            let _ = ((l.v4.wrapping_add(184_i64)), (l.v4.wrapping_add(136_i64)));
            let _ = ((l.a2.wrapping_add(192_i64)), l.v9);
            let _ = ((l.a2.wrapping_add(200_i64)), l.v10);
            let _ = ((l.a2.wrapping_add(208_i64)), l.v11);
            l.v133 = l.v11;
            let _ = ((l.a2.wrapping_add(224_i64)), (l.v11.wrapping_add(16_i64)));
            l.v137 = (l.a2.wrapping_add(112_i64));
            l.v136 = ((l.a2.wrapping_add(96_i64)) as i128);
            let _ = sub_b49f90(&[(l.v128 as i64), (l.v8 as i64)]);
            let _ = ((l.v135.wrapping_add(0_i64)), (l.v128 as i64));
            let _ = ((l.v135.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v135.wrapping_add(2_i64)), (l.a2.wrapping_add(192_i64)));
            let _ = ((l.v135.wrapping_add(3_i64)), 0_i64);
            let _ = sub_eacd58(&[(l.v142 as i64), 0_i64]);
            let _ = sub_3f795d(&[(l.v128 as i64), ((l.v128 as i64).wrapping_add(1_i64))]);
            // field: ClientManagerFuture::saved_params ([u8; 240] @ +248)
            let _ = ((l.a2.wrapping_add(248_i64)), l.v143);
            l.v4 = l.a2;
            let _ = ((l.a2.wrapping_add(232_i64)), (l.v142 as i64));
            l.v13 = sub_cd54ad(&[(l.a2.wrapping_add(208_i64))]);
            l.v15 = ((if ((l.v13 != 0_i64) && (l.v14 != 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v16 = (l.a2.wrapping_add(192_i64));
            l.v17 = (l.a2.wrapping_add(200_i64));
            l.v120 = (l.a2.wrapping_add(288_i64));
            let _ = ((l.a2.wrapping_add(288_i64)), (l.v136 as i64));
            let _ = ((l.a2.wrapping_add(304_i64)), l.v137);
            let _ = ((l.a2.wrapping_add(312_i64)), (l.v8 as i64));
            let _ = ((l.a2.wrapping_add(320_i64)), (l.v12 as i64));
            let _ = ((l.a2.wrapping_add(328_i64)), l.v16);
            let _ = ((l.a2.wrapping_add(336_i64)), l.v17);
            l.v114 = ((l.v15 as i64) as i8);
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v15 as i64));
            l.v118 = (l.a2.wrapping_add(441_i64));
            let _ = ((l.a2.wrapping_add(441_i64)), 0_i64);
            l.v18 = (_mm_unpacklo_epi64(&[(l.v8 as i64), (l.v12 as i64)]) as i128);
            return Some(51);
        }
        51 => {
            let _ = ((l.v4.wrapping_add(344_i64)), (l.v18 as i64));
            let _ = ((l.v4.wrapping_add(360_i64)), l.v16);
            let _ = ((l.v4.wrapping_add(368_i64)), l.v17);
            l.v19 = (l.v4.wrapping_add(288_i64));
            l.v20 = (l.v4.wrapping_add(296_i64));
            l.v21 = (l.v4.wrapping_add(304_i64));
            l.v122 = (l.v4.wrapping_add(376_i64));
            let _ = ((l.v4.wrapping_add(376_i64)), sub_ea9142(&[6_i64, 8_i64, 48_i64]));
            let _ = ((l.v4.wrapping_add(384_i64)), l.v22);
            let _ = ((l.v4.wrapping_add(392_i64)), 0_i64);
            let _ = sub_ea90c1(&[l.v135, 0_i64, 6_i64]);
            let _ = sub_ea90c1(&[(l.v135.wrapping_add(3_i64)), 0_i64, 16_i64]);
            l.v23 = (l.v4.wrapping_add(392_i64));
            return Some(if (l.v23 == (l.v4.wrapping_add(376_i64))) { 52 } else { 53 });
        }
        52 => {
            let _ = sub_1a07e0(&[(l.v4.wrapping_add(376_i64))]);
            return Some(53);
        }
        53 => {
            l.v24 = (l.v4.wrapping_add(384_i64));
            l.v25 = (48_i64.wrapping_mul(l.v23));
            l.v26 = (l.v135 as i128);
            l.v27 = ((l.v135.wrapping_add(2_i64)) as i128);
            let _ = ((l.v24.wrapping_add((l.v25.wrapping_add(32_i64)))), (l.v135.wrapping_add(4_i64)));
            let _ = ((l.v24.wrapping_add((l.v25.wrapping_add(16_i64)))), (l.v27 as i64));
            let _ = ((l.v24.wrapping_add(l.v25)), (l.v26 as i64));
            let _ = ((l.v4.wrapping_add(392_i64)), (l.v23.wrapping_add(1_i64)));
            return Some(if (l.v19 != -1_i64) { 54 } else { 62 });
        }
        54 => {
            l.v28 = (48_i64.wrapping_mul(l.v21));
            let _ = ((l.v135.wrapping_add(0_i64)), l.v20);
            let _ = ((l.v135.wrapping_add(2_i64)), l.v19);
            l.v116 = (l.v20.wrapping_add((6_i64.wrapping_mul(l.v21))));
            let _ = ((l.v135.wrapping_add(3_i64)), l.v116);
            l.v29 = (l.v20.wrapping_add(6_i64));
            return Some(55);
        }
        55 => {
            return Some(if (l.v28 != 0_i64) { 56 } else { 60 });
        }
        56 => {
            l.v30 = l.v20;
            return Some(if (l.v20 == -1_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(61);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v31 = (l.v20.wrapping_add(1_i64));
            l.v32 = (l.v20.wrapping_add(2_i64));
            l.v129 = (l.v20.wrapping_add(5_i64));
            l.v128 = ((l.v20.wrapping_add(3_i64)) as i128);
            let _ = sub_b4eaa0(&[l.v122, l.v31, l.v32, (l.v128 as i64)]);
            let _ = sub_3f795d(&[l.v30, l.v31]);
            l.v29 = (l.v29 as i64).wrapping_add(48_i64);
            l.v28 = (l.v28 as i64).wrapping_sub(48_i64);
            l.v20 = (l.v20 as i64).wrapping_add(6_i64);
            return Some(55);
        }
        60 => {
            l.v29 = l.v116;
            return Some(61);
        }
        61 => {
            let _ = ((l.v135.wrapping_add(1_i64)), l.v29);
            let _ = sub_eb0d84(&[]);
            l.v4 = l.a2;
            return Some(62);
        }
        62 => {
            l.v33 = (l.v4.wrapping_add(344_i64));
            l.v34 = l.v33;
            return Some(if ((l.v33.wrapping_add(80_i64)) != 0_i64) { 63 } else { 64 });
        }
        63 => {
            l.v35 = ((l.v114 as i64) as i8);
            return Some(67);
        }
        64 => {
            l.v36 = (sub_cd5592(&[(l.v4.wrapping_add(352_i64)), 0_i64]) as i8);
            l.v35 = (0_i64 as i8);
            return Some(if ((l.v36 as i64) != 0_i64) { 65 } else { 66 });
        }
        65 => {
            l.v35 = ((l.v114 as i64) as i8);
            return Some(66);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(if ((l.v35 as i64) != 0_i64) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_ea90c1(&[l.v135, 0_i64, 16_i64]);
            let _ = sub_b4eaa0(&[l.v122, 0_i64, 12_i64, l.v135]);
            l.v34 = (l.v4.wrapping_add(344_i64));
            return Some(69);
        }
        69 => {
            return Some(if ((l.v34.wrapping_add(82_i64)) != 0_i64) { 70 } else { 73 });
        }
        70 => {
            l.v37 = sub_b4d320(&[]);
            l.v39 = l.v38;
            let _ = ({ let _ = l.v141; (l.v37.wrapping_add(((((l.v38.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) });
            return Some(if ((l.v141.wrapping_add(0_i64)) != -1_i64) { 71 } else { 72 });
        }
        71 => {
            let _ = sub_b4eaa0(&[l.v122, 0_i64, 9_i64, l.v141]);
            return Some(72);
        }
        72 => {
            let _ = sub_162a2e2(&[l.v37, l.v39]);
            l.v34 = (l.v4.wrapping_add(344_i64));
            return Some(73);
        }
        73 => {
            return Some(if ((l.v34.wrapping_add(81_i64)) == 0_i64) { 74 } else { 76 });
        }
        74 => {
            return Some(97);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v40 = l.v4;
            l.v41 = (l.v4.wrapping_add(432_i64));
            let _ = ((l.v40.wrapping_add(432_i64)), 0_i64);
            l.v42 = (l.v40.wrapping_add(400_i64));
            return Some(77);
        }
        77 => {
            l.v43 = sub_b4d320(&[]);
            let _ = ((l.v40.wrapping_add(400_i64)), l.v43);
            let _ = ((l.v40.wrapping_add(408_i64)), l.v44);
            return Some(if ((l.v43.wrapping_add(((((l.v44.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) != 0_i64) { 78 } else { 89 });
        }
        78 => {
            l.v45 = ((l.v40.wrapping_add(400_i64)).wrapping_add((((((l.v40.wrapping_add(408_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            l.v47 = l.v46;
            let _ = ((l.v40.wrapping_add(416_i64)), l.v45);
            let _ = ((l.v40.wrapping_add(424_i64)), l.v46);
            return Some(79);
        }
        79 => {
            let _ = ({ let _ = (l.v128 as i64); ({ let _ = l.v45; l.a3 }) });
            return Some(if ((l.v128 as i64) == -2_i64) { 80 } else { 83 });
        }
        _ => None,
    }
}

// split-helper 3/5 | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eab86d_part2(l: &mut LocalsEAB86D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_162a2e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f78c7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2d27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd363c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2af70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0db0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0e17 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0e4a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0f1d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebb6ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = (l.v41, 3_i64);
            return Some(81);
        }
        81 => {
            let _ = (l.v118, 3_i64);
            l.v4 = l.a2;
            return Some(102);
        }
        82 => {
            return Some(83);
        }
        83 => {
            l.v143 = l.v129;
            l.v142 = ((l.v128 as i64) as i128);
            let _ = sub_ebb6ba(&[(l.a2.wrapping_add(416_i64))]);
            l.v60 = 0_i64;
            return Some(if ((l.v142 as i64) != -1_i64) { 84 } else { 85 });
        }
        84 => {
            l.v60 = ((l.v142 as i64).wrapping_add(1_i64));
            return Some(85);
        }
        85 => {
            l.v61 = 9_i64;
            return Some(if ((l.v142 as i64) != -1_i64) { 86 } else { 87 });
        }
        86 => {
            l.v61 = l.v143;
            return Some(87);
        }
        87 => {
            let _ = ((l.v140 as i64), l.v60);
            let _ = (((l.v140 as i64).wrapping_add(1_i64)), l.v61);
            let _ = ((l.v128 as i64), (l.v140 as i64));
            let _ = (((l.v128 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_eacd58(&[l.v135, 0_i64]);
            l.v48 = (l.v135.wrapping_add(0_i64));
            let _ = sub_ea9a73(&[(l.v142 as i64)]);
            return Some(90);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v48 = -1_i64;
            return Some(90);
        }
        90 => {
            let _ = sub_162a2e2(&[l.v42, (l.v42.wrapping_add(1_i64))]);
            l.v138 = ((l.v135.wrapping_add(1_i64)) as i128);
            let _ = (l.v41, 1_i64);
            return Some(if (l.v48 == -2_i64) { 91 } else { 93 });
        }
        91 => {
            return Some(81);
        }
        92 => {
            return Some(93);
        }
        93 => {
            l.v139 = ((l.v138 as i64) as i128);
            let _ = sub_cd363c(&[l.v42]);
            return Some(if (l.v48 == -1_i64) { 94 } else { 95 });
        }
        94 => {
            l.v4 = l.a2;
            return Some(96);
        }
        95 => {
            let _ = ((l.v135.wrapping_add(0_i64)), l.v48);
            let _ = ((l.v135.wrapping_add(1_i64)), (l.v139 as i64));
            l.v4 = l.a2;
            let _ = sub_b4eaa0(&[(l.a2.wrapping_add(376_i64)), 0_i64, 13_i64, l.v135]);
            return Some(96);
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v62 = (l.v4.wrapping_add(344_i64));
            let _ = sub_cd5624(&[(l.v62.wrapping_add(48_i64))]);
            let _ = sub_eb0db0(&[l.v135, (l.v62.wrapping_add(64_i64)), (l.v62.wrapping_add(72_i64))]);
            let _ = sub_cd564e(&[(l.v62.wrapping_add(48_i64))]);
            l.v63 = (l.v135.wrapping_add(1_i64));
            l.v64 = (l.v135.wrapping_add(2_i64));
            l.v65 = (16_i64.wrapping_mul((l.v135.wrapping_add(2_i64))));
            l.v66 = (l.v135.wrapping_add(1_i64));
            return Some(98);
        }
        98 => {
            return Some(if (l.v65 != 0_i64) { 99 } else { 100 });
        }
        99 => {
            l.v67 = (l.v66.wrapping_add(2_i64));
            let _ = ({ let _ = (l.v66.wrapping_add((((((l.v66.wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = (l.v4.wrapping_add(352_i64)); ({ let _ = (l.v4.wrapping_add(360_i64)); ({ let _ = (l.v4.wrapping_add(368_i64)); (l.v4.wrapping_add(376_i64)) }) }) }) });
            l.v65 = (l.v65 as i64).wrapping_sub(16_i64);
            l.v66 = l.v67;
            return Some(98);
        }
        100 => {
            l.v68 = (l.v4.wrapping_add(376_i64));
            l.v144 = ((l.v4.wrapping_add(384_i64)) as i128);
            let _ = sub_eb0e17(&[l.v63, l.v64]);
            let _ = sub_d2af70(&[(l.v135.wrapping_add(0_i64)), l.v63]);
            let _ = ((l.v4.wrapping_add(441_i64)), 1_i64);
            return Some(if (l.v68 == -1_i64) { 101 } else { 105 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            l.v72 = l.a1;
            l.result = (3_i64 as i8);
            return Some(103);
        }
        103 => {
            let _ = (l.v134, (l.result as i64));
            let _ = (l.v72, -2_i64);
            l.v99 = (3_i64 as i8);
            return Some(170);
        }
        104 => {
            return Some(105);
        }
        105 => {
            let _ = ((l.v4.wrapping_add(256_i64)), l.v68);
            let _ = ((l.v4.wrapping_add(264_i64)), (l.v144 as i64));
            let _ = sub_cd2d27(&[l.v120]);
            let _ = ((l.v4.wrapping_add(281_i64)), 0_i64);
            l.v123 = ((l.v4.wrapping_add(240_i64)) as i128);
            l.v69 = sub_cd54ad(&[(l.v4.wrapping_add(208_i64))]);
            l.v70 = (l.v4.wrapping_add(184_i64));
            let _ = (l.v120, (l.v4.wrapping_add(168_i64)));
            let _ = ((l.v120.wrapping_add(16_i64)), l.v70);
            let _ = ((l.v4.wrapping_add(312_i64)), (l.v123 as i64));
            let _ = ((l.v4.wrapping_add(328_i64)), (l.v4.wrapping_add(256_i64)));
            let _ = ((l.v4.wrapping_add(336_i64)), l.v69);
            let _ = ((l.v4.wrapping_add(344_i64)), l.v71);
            l.v49 = (l.v4.wrapping_add(2032_i64));
            let _ = ((l.v4.wrapping_add(2032_i64)), 0_i64);
            l.v50 = (l.v4.wrapping_add(288_i64));
            return Some(106);
        }
        106 => {
            l.v131 = l.v49;
            l.v53 = (l.v4.wrapping_add(312_i64));
            l.v54 = (l.v4.wrapping_add(320_i64));
            l.v55 = (l.v4.wrapping_add(328_i64));
            l.v56 = (l.v4.wrapping_add(336_i64));
            l.v57 = (l.v4.wrapping_add(344_i64));
            l.v52 = (l.v4.wrapping_add(352_i64));
            let _ = ((l.v4.wrapping_add(352_i64)), l.v50);
            l.v132 = l.v50;
            let _ = ((l.v4.wrapping_add(368_i64)), (l.v50.wrapping_add(16_i64)));
            let _ = ((l.v4.wrapping_add(376_i64)), l.v53);
            let _ = ((l.v4.wrapping_add(384_i64)), l.v54);
            let _ = ((l.v4.wrapping_add(392_i64)), l.v55);
            let _ = ((l.v4.wrapping_add(400_i64)), l.v56);
            let _ = ((l.v4.wrapping_add(408_i64)), l.v57);
            let _ = ((l.v4.wrapping_add(416_i64)), 4643985272004935680_i64);
            let _ = ((l.v4.wrapping_add(496_i64)), 3_i64);
            l.v130 = (l.v4.wrapping_add(504_i64));
            let _ = ((l.v4.wrapping_add(504_i64)), 0_i64);
            l.v58 = (3_i64 as i32);
            l.v59 = 4643985272004935680_i64;
            return Some(107);
        }
        107 => {
            let _ = ((l.v4.wrapping_add(440_i64)), (l.v52.wrapping_add(16_i64)));
            l.v117 = l.v52;
            let _ = ((l.v4.wrapping_add(424_i64)), l.v52);
            let _ = ((l.v4.wrapping_add(448_i64)), l.v53);
            let _ = ((l.v4.wrapping_add(456_i64)), l.v54);
            let _ = ((l.v4.wrapping_add(464_i64)), l.v55);
            let _ = ((l.v4.wrapping_add(472_i64)), l.v56);
            let _ = ((l.v4.wrapping_add(480_i64)), l.v57);
            let _ = ((l.v4.wrapping_add(500_i64)), (l.v58 as i64));
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.v4.wrapping_add(488_i64)), l.v59);
            return Some(108);
        }
        108 => {
            return Some(if true { 109 } else { 165 });
        }
        109 => {
            l.v3 = (l.v142 as i64);
            let _ = sub_cd5665(&[(l.v142 as i64), (l.v4.wrapping_add(424_i64))]);
            l.v79 = (l.v4.wrapping_add(448_i64));
            l.v80 = (l.v4.wrapping_add(456_i64));
            l.v81 = (l.v4.wrapping_add(464_i64));
            l.v82 = l.v4;
            l.v83 = (l.v4.wrapping_add(472_i64));
            l.v84 = ((l.v82.wrapping_add(480_i64)) as u64);
            l.v77 = (l.v82.wrapping_add(512_i64));
            let _ = ((l.v82.wrapping_add(512_i64)), (l.v142 as i64));
            let _ = ((l.v82.wrapping_add(528_i64)), l.v143);
            let _ = ((l.v82.wrapping_add(536_i64)), l.v79);
            let _ = ((l.v82.wrapping_add(544_i64)), l.v80);
            let _ = ((l.v82.wrapping_add(552_i64)), l.v81);
            let _ = ((l.v82.wrapping_add(560_i64)), l.v83);
            let _ = ((l.v82.wrapping_add(568_i64)), (l.v84 as i64));
            l.v76 = (l.v82.wrapping_add(2024_i64));
            let _ = ((l.v82.wrapping_add(2024_i64)), 0_i64);
            return Some(110);
        }
        110 => {
            l.v124 = l.v79;
            l.v119 = l.v76;
            l.v129 = (l.v77.wrapping_add(2_i64));
            l.v115 = l.v77;
            l.v128 = (l.v77 as i128);
            let _ = sub_eb0e4a(&[(l.v82.wrapping_add(576_i64)), (l.v81.wrapping_add(8_i64)), ((l.v81.wrapping_add(8_i64)).wrapping_add((48_i64.wrapping_mul((l.v81.wrapping_add(16_i64))))))]);
            l.v76 = (l.v82.wrapping_add(584_i64));
            l.v85 = (l.v82.wrapping_add(592_i64));
            l.v86 = -1_i64;
            return Some(if (l.v83 != 0_i64) { 111 } else { 118 });
        }
        111 => {
            l.v121 = (l.v82.wrapping_add(592_i64));
            l.v87 = (l.v82.wrapping_add(584_i64));
            let _ = sub_3f78c7(&[l.v135, (l.v84 as i64), 0_i64, 1_i64, 1_i64]);
            l.v86 = (l.v135.wrapping_add(1_i64));
            return Some(if ((((l.v135.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 112 } else { 114 });
        }
        112 => {
            let _ = sub_16c973(&[(l.v135.wrapping_add(1_i64)), (l.v135.wrapping_add(2_i64))]);
            return Some(113);
        }
        113 => {
            l.v142 = ((((((l.v142 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i128);
            let _ = ((l.v128 as i64), (l.v142 as i64));
            let _ = (((l.v128 as i64).wrapping_add(1_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, (l.v128 as i64), 0_i64]);
            return Some(114);
        }
        114 => {
            l.v3 = (l.v135.wrapping_add(2_i64));
            return Some(if ((l.v84 as i64) != 0_i64) { 115 } else { 116 });
        }
        115 => {
            let _ = memcpy(&[(l.v135.wrapping_add(2_i64)), l.v83, (l.v84 as i64)]);
            return Some(117);
        }
        116 => {
            l.v84 = (0_i64 as u64);
            return Some(117);
        }
        117 => {
            l.v76 = l.v87;
            l.v85 = l.v121;
            return Some(118);
        }
        118 => {
            l.v4 = l.a2;
            let _ = ((l.a2.wrapping_add(600_i64)), l.v86);
            // field: ClientManagerFuture::opt_token (Option<String> @ +608)
            let _ = ((l.a2.wrapping_add(608_i64)), l.v3);
            let _ = ((l.a2.wrapping_add(616_i64)), (l.v84 as i64));
            let _ = ((l.a2.wrapping_add(624_i64)), (l.v128 as i64));
            let _ = ((l.a2.wrapping_add(640_i64)), l.v129);
            let _ = ((l.a2.wrapping_add(648_i64)), l.v124);
            // field: ClientManagerFuture::path_str (String @ +656)
            let _ = ((l.a2.wrapping_add(656_i64)), l.v80);
            let _ = ((l.a2.wrapping_add(664_i64)), l.v76);
            let _ = ((l.a2.wrapping_add(672_i64)), l.v85);
            let _ = ((l.a2.wrapping_add(704_i64)), 0_i64);
            return Some(119);
        }
        119 => {
            l.v88 = (l.v4.wrapping_add(600_i64));
            let _ = sub_eb0f1d(&[l.v135, (l.v4.wrapping_add(600_i64)), l.a3, l.v76, l.v50]);
            l.v89 = (l.v135.wrapping_add(0_i64));
            return Some(if ((l.v135.wrapping_add(0_i64)) == -2_i64) { 120 } else { 123 });
        }
        _ => None,
    }
}

// split-helper 4/5 | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eab86d_part3(l: &mut LocalsEAB86D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4de676 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9c34 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = (l.v119, 3_i64);
            l.v112 = (3_i64 as i8);
            return Some(121);
        }
        121 => {
            let _ = (l.v130, (l.v112 as i64));
            let _ = (l.v131, 3_i64);
            l.result = (4_i64 as i8);
            l.v72 = l.a1;
            return Some(103);
        }
        122 => {
            return Some(123);
        }
        123 => {
            l.v90 = (l.v135.wrapping_add(1_i64));
            l.v91 = (l.v135.wrapping_add(2_i64));
            l.v92 = (l.v135.wrapping_add(3_i64));
            l.v93 = (l.v135.wrapping_add(4_i64));
            l.v136 = ((l.v135.wrapping_add(5_i64)) as i128);
            let _ = sub_ea9c34(&[l.v88]);
            l.v94 = 0_i64;
            return Some(if (l.v89 == -1_i64) { 124 } else { 125 });
        }
        124 => {
            l.v93 = l.v92;
            return Some(126);
        }
        125 => {
            let _ = (l.v141, (l.v136 as i64));
            l.v94 = l.v90;
            l.v90 = l.v91;
            l.v91 = l.v92;
            return Some(126);
        }
        126 => {
            l.v4 = l.a2;
            let _ = sub_4de676(&[(l.a2.wrapping_add(576_i64)), (l.a2.wrapping_add(584_i64))]);
            l.v138 = (l.v141 as i128);
            let _ = ((l.a2.wrapping_add(2024_i64)), 1_i64);
            l.v139 = ((l.v138 as i64) as i128);
            let _ = sub_ea9bfe(&[l.v115]);
            return Some(if (l.v89 == -1_i64) { 127 } else { 129 });
        }
        127 => {
            return Some(165);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = (l.v135, (l.v139 as i64));
            let _ = ((l.a2.wrapping_add(512_i64)), l.v89);
            let _ = ((l.a2.wrapping_add(520_i64)), l.v94);
            let _ = ((l.a2.wrapping_add(528_i64)), l.v90);
            let _ = ((l.a2.wrapping_add(536_i64)), l.v91);
            let _ = ((l.a2.wrapping_add(544_i64)), l.v93);
            let _ = ((l.a2.wrapping_add(552_i64)), l.v135);
            return Some(if ((l.a2.wrapping_add(500_i64)) == 0_i64) { 130 } else { 133 });
        }
        130 => {
            return Some(131);
        }
        131 => {
            l.v125 = l.v93;
            l.v140 = ((l.a2.wrapping_add(552_i64)) as i128);
            return Some(166);
        }
        132 => {
            return Some(133);
        }
        133 => {
            l.v7 = 0_i64;
            l.v5 = 0_i64;
            return Some(134);
        }
        134 => {
            return Some(if (l.v7 == 14_i64) { 135 } else { 137 });
        }
        135 => {
            return Some(131);
        }
        136 => {
            return Some(137);
        }
        137 => {
            l.v95 = ((if ((0_i64.wrapping_add(l.v7)) == (l.a2.wrapping_add(560_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v7 = (l.v7 as i64).wrapping_add(2_i64);
            return Some(if (!((l.v95 as i64) != 0_i64)) { 134 } else { 138 });
        }
        138 => {
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            l.v78 = ((l.a2.wrapping_add(488_i64)) as f64);
            l.v75 = (l.a2.wrapping_add(568_i64));
            let _ = ((l.a2.wrapping_add(568_i64)), (l.v78 as i64));
            l.v74 = (l.a2.wrapping_add(680_i64));
            let _ = ((l.a2.wrapping_add(680_i64)), 0_i64);
            return Some(139);
        }
        139 => {
            return Some(if ((l.v78 as i64) > ((0.0_f64).to_bits() as i64)) { 140 } else { 164 });
        }
        140 => {
            l.v96 = (({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v78 as i64).wrapping_div(_d) } }) as f64);
            l.v97 = 0_i64;
            return Some(if (((l.v96 as i64).wrapping_shr((57_i64 as u32))) >= 31_i64) { 141 } else { 159 });
        }
        141 => {
            l.v102 = ((((l.v96 as i64) & 4503599627370495_i64).wrapping_add(4503599627370496_i64)) as u64);
            l.v103 = ((l.v96 as i64).wrapping_shr((52_i64 as u32)));
            return Some(if (((l.v96 as i64).wrapping_shr((52_i64 as u32))) >= 1023_i64) { 142 } else { 153 });
        }
        142 => {
            return Some(if (l.v103 >= 1075_i64) { 143 } else { 147 });
        }
        143 => {
            return Some(if (l.v103 >= 1087_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(113);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v98 = (((l.v102 as i64).wrapping_shl(((l.v103.wrapping_sub(51_i64)) as u32))) as u64);
            return Some(152);
        }
        147 => {
            l.v108 = (((l.v102 as i64).wrapping_shr(((51_i64.wrapping_sub(l.v103)) as u32))) as u64);
            l.v110 = ((1000000000_i64.wrapping_mul((((l.v96 as i64).wrapping_shl(((l.v103.wrapping_add(1_i64)) as u32))) & 4503599627370495_i64))) as i128);
            l.v109 = ((l.v110 as i64).wrapping_shr((52_i64 as u32)));
            let _ = (DWORD2(&[(l.v110 as i64)]), 0_i64);
            return Some(if (((l.v110 as i64) & 2251799813685248_i64) != 0_i64) { 148 } else { 149 });
        }
        148 => {
            let _ = (DWORD2(&[(l.v110 as i64)]), ((l.v109 & 1_i64) | (if (((l.v110 as i64) & 4503599627369984_i64) != 2251799813685248_i64) { 1_i64 } else { 0_i64 })));
            return Some(149);
        }
        149 => {
            l.v97 = (l.v109.wrapping_add(DWORD2(&[(l.v110 as i64)])));
            let _ = (0_i64, (if (l.v97 == 1000000000_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v97 == 1000000000_i64) { 150 } else { 151 });
        }
        150 => {
            l.v97 = 0_i64;
            return Some(151);
        }
        151 => {
            l.v98 = ((0_i64.wrapping_add((l.v108 as i64))) as u64);
            return Some(152);
        }
        152 => {
            return Some(158);
        }
        153 => {
            l.v104 = sub_1fa1ea0(&[(((l.v96 as i64) & 4503599627370495_i64).wrapping_add(4503599627370496_i64)), 0_i64, (l.v103.wrapping_add(45_i64))]);
            l.v106 = ((__PAIR128__(&[(l.v105 as i64), l.v104]).wrapping_mul(1000000000_i64)).wrapping_shr((64_i64 as u32)));
            l.v107 = (0_i64 as i32);
            return Some(if (l.v106 < 0_i64) { 154 } else { 155 });
        }
        154 => {
            l.v107 = (((((((l.v106 as u64) >> 32) as u8) as i64) & 1_i64) | (if (((1000000000_i64.wrapping_mul(l.v104)) | (l.v106 ^ 2147483648_i64)) != 0_i64) { 1_i64 } else { 0_i64 })) as i32);
            return Some(155);
        }
        155 => {
            l.v97 = ((((l.v106 as u64) >> 32) as i64).wrapping_add((l.v107 as i64)));
            l.v98 = ((if (l.v97 == 1000000000_i64) { 1_i64 } else { 0_i64 }) as u64);
            return Some(if (l.v97 == 1000000000_i64) { 156 } else { 157 });
        }
        156 => {
            l.v97 = 0_i64;
            return Some(157);
        }
        157 => {
            return Some(158);
        }
        158 => {
            return Some(160);
        }
        159 => {
            l.v98 = (0_i64 as u64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/5 | addr=0xeab86d | source=crates/kr-net/src/http.rs:2 | blocks=160..172
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_eab86d_part4(l: &mut LocalsEAB86D, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2d7a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e54 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a73 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9abe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9b55 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9bb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = sub_19d2a80(&[l.v135, (l.v98 as i64), l.v97, 0_i64]);
            let _ = qmemcpy(&[(l.v4.wrapping_add(576_i64)), l.v135, 104_i64]);
            return Some(if (sub_19d1480(&[(l.v4.wrapping_add(576_i64))]) != 0_i64) { 161 } else { 163 });
        }
        161 => {
            let _ = (l.v74, 3_i64);
            l.v112 = (4_i64 as i8);
            return Some(121);
        }
        162 => {
            return Some(163);
        }
        163 => {
            let _ = sub_cd2e54(&[(l.v4.wrapping_add(576_i64))]);
            return Some(164);
        }
        164 => {
            let _ = ((l.v4.wrapping_add(680_i64)), 1_i64);
            let _ = sub_cd2e27(&[l.v75, l.v49, l.v5, l.v7]);
            let _ = (((l.v4.wrapping_add(500_i64)).wrapping_neg()).wrapping_neg());
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.v4.wrapping_add(488_i64)), ((l.v4.wrapping_add(488_i64)).wrapping_add((l.v4.wrapping_add(488_i64)))));
            let _ = sub_cd2e37(&[(l.v4.wrapping_add(512_i64))]);
            return Some(108);
        }
        165 => {
            l.v125 = l.v93;
            return Some(166);
        }
        166 => {
            let _ = sub_cd2c2a(&[(l.a2.wrapping_add(424_i64))]);
            let _ = (l.a1, l.v89);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v94);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v90);
            let _ = ((l.a1.wrapping_add(3_i64)), l.v91);
            let _ = ((l.a1.wrapping_add(4_i64)), l.v125);
            let _ = ((l.a1.wrapping_add(5_i64)), (l.v140 as i64));
            l.v99 = (1_i64 as i8);
            let _ = ((l.a2.wrapping_add(504_i64)), 1_i64);
            let _ = sub_ea9bb0(&[l.v117]);
            l.v72 = l.a1;
            l.v101 = l.a1;
            let _ = ((l.a2.wrapping_add(2032_i64)), 1_i64);
            l.result = (4_i64 as i8);
            return Some(if (l.v101 == -2_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(103);
        }
        168 => {
            return Some(169);
        }
        169 => {
            let _ = sub_ea9b55(&[l.v132, l.v100, l.a1]);
            let _ = sub_cd2d7a(&[(l.a2.wrapping_add(256_i64))]);
            let _ = sub_3f795d(&[(l.a2.wrapping_add(232_i64)), (l.a2.wrapping_add(240_i64))]);
            let _ = sub_ea9a73(&[(l.a2.wrapping_add(208_i64))]);
            let _ = ((l.a2.wrapping_add(280_i64)), 1_i64);
            l.result = (sub_ea9abe(&[l.v133]) as i8);
            return Some(170);
        }
        170 => {
            let _ = ((l.v4.wrapping_add(2040_i64)), (l.v99 as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        171 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xeab86d | size=4618B | source=crates/kr-net/src/http.rs:2
// attributed_module=kr_net::util | attr_crate=kr-net | attr_source=crates/kr-net/src/util.rs:4 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eab86d(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = LocalsEAB86D {
        a1,
        a2,
        a3,
        result: 0_i8,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_u64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_u64,
        v109: 0_i64,
        v11: 0_i64,
        v110: 0_i128,
        v112: 0_i8,
        v114: 0_i8,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i128,
        v124: 0_i64,
        v125: 0_i64,
        v128: 0_i128,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i128,
        v141: 0_i64,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i128,
        v15: false,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i128,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i128,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i8,
        v36: 0_i8,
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
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i32,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0.0_f64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u64,
        v85: 0_i64,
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
        v95: false,
        v96: 0.0_f64,
        v97: 0_i64,
        v98: 0_u64,
        v99: 0_i8,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_eab86d_part0(&mut l, _pc),
            1 => sub_eab86d_part1(&mut l, _pc),
            2 => sub_eab86d_part2(&mut l, _pc),
            3 => sub_eab86d_part3(&mut l, _pc),
            4 => sub_eab86d_part4(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6c9bc0 | size=746B | source=crates/kr-net/src/http.rs:19
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:19 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_6c9bc0(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i64 = 0_i64;
    let mut v32: i64 = 0_i64;
    let mut v33: i64 = 0_i64;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: i64 = 0_i64;
    let mut v38: i64 = 0_i64;
    let mut v39: i128 = 0_i128;
    let mut v40: i128 = 0_i128;
    let mut v41: i64 = 0_i64;
    let mut v42: i64 = 0_i64;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i128 = 0_i128;
    let mut v46: i64 = 0_i64;
    let mut v47: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9eb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a2.wrapping_add(1512_i64)) != 0_i64) { 1 } else { 20 };
            }
            1 => {
                _pc = if ((a2.wrapping_add(1512_i64)) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                let _ = sub_5eb560(&[v46, (a2.wrapping_add(88_i64)), a3]);
                v24 = (v46.wrapping_add(0_i64));
                _pc = if ((v46.wrapping_add(0_i64)) == -2_i64) { 5 } else { 8 };
            }
            5 => {
                let _ = (a1, -2_i64);
                result = (3_i64 as i8);
                _pc = 6;
            }
            6 => {
                let _ = ((a2.wrapping_add(1512_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v26 = (v46.wrapping_add(1_i64));
                v27 = (v47.wrapping_add(0_i64));
                v39 = (v47 as i128);
                v43 = ((v47.wrapping_add(1_i64)) as i128);
                v44 = ((v47.wrapping_add(3_i64)) as i128);
                let _ = sub_5e8e10(&[(a2.wrapping_add(88_i64))]);
                _pc = if (v24 == -1_i64) { 9 } else { 13 };
            }
            9 => {
                v28 = 0_i64;
                v29 = ((v39 as i64) as i128);
                _pc = if ((a2.wrapping_add(64_i64)) == 0_i64) { 10 } else { 12 };
            }
            10 => {
                _pc = 15;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                _pc = 18;
            }
            13 => {
                v45 = ((v44 as i64) as i128);
                v28 = v26;
                v26 = v27;
                v29 = ((v43 as i64) as i128);
                _pc = if ((a2.wrapping_add(64_i64)) == 0_i64) { 14 } else { 17 };
            }
            14 => {
                _pc = 15;
            }
            15 => {
                let _ = (a1, v24);
                let _ = ((a1.wrapping_add(8_i64)), v28);
                let _ = ((a1.wrapping_add(16_i64)), v26);
                let _ = ((a1.wrapping_add(24_i64)), (v29 as i64));
                let _ = ((a1.wrapping_add(40_i64)), (v45 as i64));
                result = (1_i64 as i8);
                _pc = 6;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                v40 = ((v29 as i64) as i128);
                let _ = free(&[(a2.wrapping_add(72_i64))]);
                v29 = ((v40 as i64) as i128);
                _pc = 15;
            }
            19 => {
                _pc = 20;
            }
            20 => {
                v6 = (a2.wrapping_add(24_i64));
                v7 = (a2.wrapping_add(32_i64));
                v8 = (a2.wrapping_add(40_i64));
                v9 = (a2.wrapping_add(48_i64));
                v10 = (a2.wrapping_add(56_i64));
                v11 = (v8.wrapping_add(16_i64));
                _pc = if (v11 != 0_i64) { 21 } else { 35 };
            }
            21 => {
                v33 = (a2.wrapping_add(56_i64));
                v35 = (a2.wrapping_add(48_i64));
                v41 = (a2.wrapping_add(32_i64));
                v37 = v6;
                v12 = a3;
                v10 = (v8.wrapping_add(8_i64));
                v3 = (32_i64.wrapping_mul(v11));
                v13 = malloc(&[(32_i64.wrapping_mul(v11))]);
                _pc = if (v13 == 0_i64) { 22 } else { 24 };
            }
            22 => {
                let _ = sub_16c973(&[8_i64, (32_i64.wrapping_mul(v11))]);
                _pc = 49;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                a3 = v12;
                _pc = if (v11 == 1_i64) { 25 } else { 26 };
            }
            25 => {
                v14 = 0_i64;
                v7 = v41;
                v15 = v10;
                v10 = v33;
                _pc = 32;
            }
            26 => {
                v15 = v10;
                v16 = (v10.wrapping_add(88_i64));
                v17 = (v13.wrapping_add(56_i64));
                v14 = 0_i64;
                _pc = 27;
            }
            27 => {
                v18 = ((v16.wrapping_sub(56_i64)) as i128);
                let _ = ((v17.wrapping_sub(56_i64)), (v16.wrapping_sub(80_i64)));
                let _ = ((v17.wrapping_sub(40_i64)), (v18 as i64));
                v19 = ((v16.wrapping_sub(8_i64)) as i128);
                let _ = ((v17.wrapping_sub(24_i64)), (v16.wrapping_sub(32_i64)));
                let _ = ((v17.wrapping_sub(8_i64)), (v19 as i64));
                v14 = (v14 as i64).wrapping_add(2_i64);
                v16 = (v16 as i64).wrapping_add(96_i64);
                v17 = (v17 as i64).wrapping_add(64_i64);
                _pc = if ((v11 & -2_i64) != v14) { 27 } else { 28 };
            }
            28 => {
                v7 = v41;
                v10 = v33;
                _pc = if ((v11 & 1_i64) == 0_i64) { 29 } else { 31 };
            }
            29 => {
                _pc = 33;
            }
            30 => {
                _pc = 31;
            }
            31 => {
                _pc = 32;
            }
            32 => {
                v20 = ((v15.wrapping_add(((48_i64.wrapping_mul(v14)).wrapping_add(8_i64)))) as i128);
                v21 = ((v15.wrapping_add(((48_i64.wrapping_mul(v14)).wrapping_add(32_i64)))) as i128);
                v22 = (32_i64.wrapping_mul(v14));
                let _ = ((v13.wrapping_add(v22)), (v20 as i64));
                let _ = ((v13.wrapping_add((v22.wrapping_add(16_i64)))), (v21 as i64));
                _pc = 33;
            }
            33 => {
                v6 = v37;
                v9 = v35;
                _pc = 36;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                v13 = 0_i64;
                _pc = 36;
            }
            36 => {
                let _ = ((a2.wrapping_add(64_i64)), v11);
                let _ = ((a2.wrapping_add(72_i64)), v13);
                let _ = ((a2.wrapping_add(80_i64)), v11);
                _pc = if (v9 == 0_i64) { 37 } else { 40 };
            }
            37 => {
                v10 = -1_i64;
                _pc = 38;
            }
            38 => {
                let _ = ((a2.wrapping_add(88_i64)), v10);
                let _ = ((a2.wrapping_add(96_i64)), v3);
                let _ = ((a2.wrapping_add(104_i64)), v10);
                let _ = ((a2.wrapping_add(112_i64)), a2);
                let _ = ((a2.wrapping_add(128_i64)), (a2.wrapping_add(16_i64)));
                let _ = ((a2.wrapping_add(136_i64)), v6);
                let _ = ((a2.wrapping_add(144_i64)), v7);
                let _ = ((a2.wrapping_add(152_i64)), v13);
                let _ = ((a2.wrapping_add(160_i64)), v11);
                let _ = ((a2.wrapping_add(192_i64)), 0_i64);
                _pc = 4;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                _pc = if (v10 < 0_i64) { 41 } else { 42 };
            }
            41 => {
                let _ = sub_16c9a0(&[v7, v6, a3]);
                _pc = 42;
            }
            42 => {
                _pc = if (v10 == 0_i64) { 43 } else { 45 };
            }
            43 => {
                v3 = 1_i64;
                v10 = 0_i64;
                _pc = 38;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                v42 = v7;
                v38 = v6;
                v36 = v13;
                v34 = a3;
                v23 = malloc(&[v10]);
                _pc = if (v23 != 0_i64) { 46 } else { 48 };
            }
            46 => {
                v3 = v23;
                let _ = memcpy(&[v23, v9, v10]);
                a3 = v34;
                v13 = v36;
                v6 = v38;
                v7 = v42;
                _pc = 38;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                _pc = 49;
            }
            49 => {
                let _ = sub_16c973(&[1_i64, v10]);
                return (sub_6c9eb0(&[v31, v32, v30]) as i8);
            }
            50 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// split-locals | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=313 | chunks=8
#[allow(dead_code)]
struct Locals711B70 {
    a1: i64,
    a2: i64,
    a3: f64,
    a4: i64,
    ptr: i64,
    result: i8,
    v10: i64,
    v100: i64,
    v101: i128,
    v102: i32,
    v103: i32,
    v104: i64,
    v105: i64,
    v106: i32,
    v107: i64,
    v108: i64,
    v109: i8,
    v11: i64,
    v111: i64,
    v112: i128,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: f64,
    v118: i64,
    v119: i64,
    v12: u64,
    v120: i64,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v127: i128,
    v128: i64,
    v129: i128,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: i64,
    v136: i128,
    v137: i128,
    v138: i128,
    v139: i128,
    v14: i64,
    v140: i64,
    v141: i128,
    v142: i128,
    v143: i64,
    v144: i128,
    v145: i128,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: u64,
    v19: u8,
    v20: i64,
    v21: i64,
    v22: i128,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i64,
    v33: i64,
    v34: i64,
    v35: u64,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: bool,
    v4: u128,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: bool,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: u64,
    v59: u64,
    v60: u64,
    v61: u64,
    v62: i64,
    v63: i64,
    v64: u64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: i64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: u64,
    v76: i64,
    v77: i64,
    v78: i32,
    v79: i64,
    v8: i64,
    v80: i32,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: i64,
    v86: i64,
    v87: i64,
    v88: bool,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i8,
    v93: i128,
    v94: i64,
    v95: u32,
    v96: i64,
    v97: i32,
    v98: i128,
    v99: i64,
    _ret: i8,
}

// split-helper 1/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part0(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = (((l.v4 as i64).wrapping_add(1_i64)), l.a4);
            l.v135 = ((l.v4 as i64).wrapping_add(1_i64));
            l.v134 = l.a1;
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 0_i64) { 1 } else { 42 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 3_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(62);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v140 = (l.a2.wrapping_add(280_i64));
            l.v7 = (l.a2.wrapping_add(72_i64));
            return Some(match (l.a2.wrapping_add(280_i64)) {
                0_i64 => 6, /* unrecovered variant at 0x711b70 */
                1_i64 => 8, /* unrecovered variant at 0x711b70 */
                2_i64 => 10, /* unrecovered variant at 0x711b70 */
                3_i64 => 12, /* unrecovered variant at 0x711b70 */
                4_i64 => 24, /* unrecovered variant at 0x711b70 */
                _ => 41, /* unrecovered default arm at 0x711b70 */
            });
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v8 = (l.a2.wrapping_add(144_i64));
            l.v9 = (l.a2.wrapping_add(152_i64));
            l.v10 = (l.a2.wrapping_add(160_i64));
            return Some(43);
        }
        7 => {
            return Some(8);
        }
        8 => {
            return Some(178);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(151);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v124 = (l.a2.wrapping_add(441_i64));
            l.v80 = ((l.a2.wrapping_add(441_i64)) as i32);
            l.v37 = (l.a2.wrapping_add(288_i64));
            l.v133 = (l.a2.wrapping_add(288_i64));
            l.v118 = (l.a2.wrapping_add(72_i64));
            return Some(if ((l.v80 as i64) != 0_i64) { 13 } else { 22 });
        }
        13 => {
            return Some(if ((l.v80 as i64) != 3_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(15);
        }
        15 => {
            l.v45 = (l.a2.wrapping_add(432_i64));
            l.v46 = (l.a2.wrapping_add(400_i64));
            return Some(if ((l.a2.wrapping_add(432_i64)) != 0_i64) { 16 } else { 20 });
        }
        16 => {
            return Some(if ((l.a2.wrapping_add(432_i64)) != 3_i64) { 17 } else { 18 });
        }
        17 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(18);
        }
        18 => {
            l.v122 = (l.a2.wrapping_add(400_i64));
            l.v53 = (l.a2.wrapping_add(416_i64));
            l.v55 = (l.a2.wrapping_add(424_i64));
            return Some(125);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(111);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v22 = (_mm_loadu_si128(&[(l.a2.wrapping_add(312_i64))]) as i128);
            l.v20 = (l.a2.wrapping_add(328_i64));
            l.v21 = (l.a2.wrapping_add(336_i64));
            l.v19 = ((l.a2.wrapping_add(440_i64)) as u8);
            return Some(41);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v123 = (l.a2.wrapping_add(2032_i64));
            return Some(if ((l.a2.wrapping_add(2032_i64)) != 0_i64) { 25 } else { 39 });
        }
        25 => {
            return Some(if ((l.a2.wrapping_add(2032_i64)) == 3_i64) { 26 } else { 38 });
        }
        26 => {
            l.v125 = (l.a2.wrapping_add(504_i64));
            l.v72 = (l.a2.wrapping_add(352_i64));
            l.v120 = (l.a2.wrapping_add(72_i64));
            return Some(match (l.a2.wrapping_add(504_i64)) {
                0_i64 => 28, /* unrecovered variant at 0x711b70 */
                1_i64 => 30, /* unrecovered variant at 0x711b70 */
                2_i64 => 31, /* unrecovered variant at 0x711b70 */
                3_i64 => 33, /* unrecovered variant at 0x711b70 */
                4_i64 => 35, /* unrecovered variant at 0x711b70 */
                _ => 37, /* unrecovered default arm at 0x711b70 */
            });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v73 = (l.a2.wrapping_add(376_i64));
            l.v74 = (l.a2.wrapping_add(384_i64));
            l.v75 = ((l.a2.wrapping_add(392_i64)) as u64);
            l.v76 = (l.a2.wrapping_add(400_i64));
            l.v77 = (l.a2.wrapping_add(408_i64));
            l.v78 = ((l.a2.wrapping_add(496_i64)) as i32);
            l.v79 = (l.a2.wrapping_add(416_i64));
            return Some(213);
        }
        29 => {
            return Some(30);
        }
        30 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(31);
        }
        31 => {
            return Some(151);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(226);
        }
        34 => {
            return Some(35);
        }
        35 => {
            return Some(253);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(39);
        }
        39 => {
            l.v73 = (l.a2.wrapping_add(312_i64));
            l.v74 = (l.a2.wrapping_add(320_i64));
            l.v75 = ((l.a2.wrapping_add(328_i64)) as u64);
            l.v76 = (l.a2.wrapping_add(336_i64));
            l.v77 = (l.a2.wrapping_add(344_i64));
            return Some(212);
        }
        _ => None,
    }
}

// split-helper 2/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part1(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(56);
        }
        42 => {
            l.v8 = (l.a2.wrapping_add(48_i64));
            l.v9 = (l.a2.wrapping_add(56_i64));
            l.v10 = (l.a2.wrapping_add(64_i64));
            l.v7 = (l.a2.wrapping_add(72_i64));
            let _ = ((l.a2.wrapping_add(72_i64)), l.a2);
            let _ = ((l.a2.wrapping_add(88_i64)), (l.a2.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(96_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(120_i64)), (l.a2.wrapping_add(24_i64)));
            let _ = ((l.a2.wrapping_add(136_i64)), (l.a2.wrapping_add(40_i64)));
            let _ = ((l.a2.wrapping_add(144_i64)), l.v8);
            let _ = ((l.a2.wrapping_add(152_i64)), l.v9);
            let _ = ((l.a2.wrapping_add(160_i64)), l.v10);
            l.v140 = (l.a2.wrapping_add(280_i64));
            let _ = ((l.a2.wrapping_add(280_i64)), 0_i64);
            return Some(43);
        }
        43 => {
            let _ = ((l.a2.wrapping_add(281_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(168_i64)), (l.a2.wrapping_add(120_i64)));
            let _ = ((l.a2.wrapping_add(184_i64)), (l.a2.wrapping_add(136_i64)));
            let _ = ((l.a2.wrapping_add(192_i64)), l.v9);
            let _ = ((l.a2.wrapping_add(200_i64)), l.v10);
            let _ = ((l.a2.wrapping_add(208_i64)), l.v7);
            l.v118 = l.v7;
            let _ = ((l.a2.wrapping_add(224_i64)), (l.v7.wrapping_add(16_i64)));
            l.v143 = (l.a2.wrapping_add(112_i64));
            l.v142 = ((l.a2.wrapping_add(96_i64)) as i128);
            l.v11 = l.v8;
            l.v12 = ((l.v8.wrapping_add(16_i64)) as u64);
            return Some(if ((((l.v12 as i64) & 8_i64) != 0_i64) || (((l.v12 as i64) >= -16_i64) || (({ l.v13 = (l.v8.wrapping_add(16_i64)); (l.v13 as i64) }) != _InterlockedCompareExchange64(&[(l.v11.wrapping_add(16_i64)), ((l.v12 as i64).wrapping_add(16_i64)), (l.v12 as i64)])))) { 44 } else { 45 });
        }
        44 => {
            let _ = sub_1a1370(&[(l.v11.wrapping_add(16_i64))]);
            return Some(45);
        }
        45 => {
            l.v14 = (l.v11.wrapping_add(40_i64));
            return Some(if (l.v14 != 0_i64) { 46 } else { 50 });
        }
        46 => {
            l.v15 = (l.v11.wrapping_add(32_i64));
            l.v16 = malloc(&[(l.v11.wrapping_add(40_i64))]);
            return Some(if (l.v16 == 0_i64) { 47 } else { 49 });
        }
        47 => {
            let _ = sub_16c973(&[1_i64, l.v14]);
            return Some(177);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v17 = l.v16;
            let _ = memcpy(&[l.v16, l.v15, l.v14]);
            return Some(51);
        }
        50 => {
            l.v17 = (0_i64.wrapping_add(1_i64));
            return Some(51);
        }
        51 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v14);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v17);
            let _ = (((l.v127 as i64).wrapping_add(0_i64)), l.v14);
            return Some(if ((_InterlockedExchangeAdd64(&[(l.v11.wrapping_add(16_i64)), -16_i64]) & -14_i64) == 18_i64) { 52 } else { 53 });
        }
        52 => {
            let _ = sub_1a1100(&[(l.v11.wrapping_add(16_i64))]);
            return Some(53);
        }
        53 => {
            l.v18 = ((l.a2.wrapping_add(168_i64)) as u64);
            let _ = (l.v128, l.ptr);
            let _ = ((l.v128.wrapping_add(8_i64)), 0_i64);
            let _ = ((l.v128.wrapping_add(16_i64)), (l.a2.wrapping_add(192_i64)));
            let _ = (((l.v129 as i64).wrapping_add(0_i64)), 0_i64);
            let _ = sub_30d440(&[(l.v136 as i64), 0_i64, l.v128]);
            return Some(if ((l.ptr.wrapping_add(0_i64)) != 0_i64) { 54 } else { 55 });
        }
        54 => {
            let _ = free(&[(l.ptr.wrapping_add(1_i64))]);
            return Some(55);
        }
        55 => {
            // field: ClientManagerFuture::saved_params ([u8; 240] @ +248)
            let _ = ((l.a2.wrapping_add(248_i64)), ((l.v137 as i64).wrapping_add(0_i64)));
            let _ = ((l.a2.wrapping_add(232_i64)), (l.v136 as i64));
            l.v19 = ((if (((l.a2.wrapping_add(208_i64)) != -1_i64) && ((l.a2.wrapping_add(224_i64)) != 0_i64)) { 1_i64 } else { 0_i64 }) as u8);
            l.v20 = (l.a2.wrapping_add(192_i64));
            l.v21 = (l.a2.wrapping_add(200_i64));
            l.v133 = (l.a2.wrapping_add(288_i64));
            let _ = ((l.a2.wrapping_add(288_i64)), (l.v142 as i64));
            let _ = ((l.a2.wrapping_add(304_i64)), l.v143);
            let _ = ((l.a2.wrapping_add(312_i64)), l.v8);
            let _ = ((l.a2.wrapping_add(320_i64)), (l.v18 as i64));
            let _ = ((l.a2.wrapping_add(328_i64)), l.v20);
            let _ = ((l.a2.wrapping_add(336_i64)), l.v21);
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v19 as i64));
            l.v124 = (l.a2.wrapping_add(441_i64));
            let _ = ((l.a2.wrapping_add(441_i64)), 0_i64);
            l.v22 = (_mm_unpacklo_epi64(&[l.v8, (l.v18 as i64)]) as i128);
            return Some(56);
        }
        56 => {
            let _ = ((l.a2.wrapping_add(344_i64)), (l.v22 as i64));
            let _ = ((l.a2.wrapping_add(360_i64)), l.v20);
            let _ = ((l.a2.wrapping_add(368_i64)), l.v21);
            l.v23 = (l.a2.wrapping_add(288_i64));
            l.v121 = (l.a2.wrapping_add(296_i64));
            l.v24 = (l.a2.wrapping_add(304_i64));
            l.v25 = malloc(&[288_i64]);
            return Some(if (l.v25 == 0_i64) { 57 } else { 59 });
        }
        57 => {
            return Some(311);
        }
        58 => {
            return Some(59);
        }
        59 => {
            l.v26 = l.v25;
            let _ = ((l.a2.wrapping_add(376_i64)), 6_i64);
            let _ = ((l.a2.wrapping_add(384_i64)), l.v25);
            let _ = ((l.a2.wrapping_add(392_i64)), 0_i64);
            l.v27 = malloc(&[6_i64]);
            return Some(if (l.v27 == 0_i64) { 60 } else { 63 });
        }
        60 => {
            return Some(61);
        }
        61 => {
            let _ = sub_16c973(&[1_i64, 6_i64]);
            return Some(62);
        }
        62 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(63);
        }
        63 => {
            l.v28 = l.v27;
            let _ = ((l.v27.wrapping_add(2_i64)), 29808_i64);
            let _ = (l.v27, 1701012289_i64);
            let _ = ((l.v4 as i64), malloc(&[16_i64]));
            return Some(if ((l.v4 as i64) != 0_i64) { 64 } else { 310 });
        }
        64 => {
            let _ = ((l.v4 as i64), 0_i64);
            let _ = (l.v26, 6_i64);
            let _ = ((l.v26.wrapping_add(1_i64)), l.v28);
            let _ = ((l.v26.wrapping_add(2_i64)), 6_i64);
            let _ = ((l.v26.wrapping_add(3_i64)), 16_i64);
            let _ = ((l.v26.wrapping_add(4_i64)), (l.v4 as i64));
            let _ = ((l.v26.wrapping_add(5_i64)), 16_i64);
            let _ = ((l.a2.wrapping_add(392_i64)), 1_i64);
            return Some(if (l.v23 != -1_i64) { 65 } else { 90 });
        }
        65 => {
            l.v131 = l.v23;
            l.v132 = (((((l.v132 as i64) >> 8) << 8) | (((l.v19 as i64) as u8) as i64)));
            l.v29 = l.v121;
            l.v30 = (l.v121.wrapping_add((48_i64.wrapping_mul(l.v24))));
            return Some(if (l.v24 != 0_i64) { 66 } else { 78 });
        }
        66 => {
            l.v29 = (l.v121.wrapping_add(48_i64));
            return Some(67);
        }
        67 => {
            return Some(if true { 68 } else { 77 });
        }
        68 => {
            l.v31 = (l.v29.wrapping_sub(6_i64));
            return Some(if (l.v31 == -1_i64) { 69 } else { 71 });
        }
        69 => {
            return Some(77);
        }
        70 => {
            return Some(71);
        }
        71 => {
            l.v32 = (l.v29.wrapping_sub(48_i64));
            l.v33 = (l.v29.wrapping_sub(5_i64));
            l.v34 = (l.v29.wrapping_sub(4_i64));
            let _ = qmemcpy(&[l.v128, (l.v29.wrapping_sub(24_i64)), 0_i64]);
            let _ = sub_b4eaa0(&[(l.a2.wrapping_add(376_i64)), l.v33, l.v34, l.v128]);
            return Some(if (l.v31 != 0_i64) { 72 } else { 73 });
        }
        72 => {
            let _ = free(&[l.v33]);
            return Some(73);
        }
        73 => {
            l.v29 = (l.v29 as i64).wrapping_add(48_i64);
            return Some(if ((l.v32.wrapping_add(48_i64)) == l.v30) { 74 } else { 76 });
        }
        74 => {
            return Some(87);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(67);
        }
        77 => {
            return Some(78);
        }
        78 => {
            l.v4 = ((-6148914691236517205_i64.wrapping_mul((l.v30.wrapping_sub(l.v29)))) as u128);
            return Some(if (l.v30 != l.v29) { 79 } else { 86 });
        }
        79 => {
            l.v35 = (({ let _d = 0_i64; if _d == 0 { 0_i64 } else { (l.v30.wrapping_sub(l.v29)).wrapping_div(_d) } }) as u64);
            l.v36 = (l.v29.wrapping_add(32_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part2(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v36.wrapping_sub(4_i64)) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[(l.v36.wrapping_sub(3_i64))]);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v36.wrapping_sub(1_i64)) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            return Some(84);
        }
        84 => {
            l.v36 = (l.v36 as i64).wrapping_add(6_i64);
            l.v35 = (l.v35 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v35 as i64) != 0_i64) { 80 } else { 85 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v19 = (l.v132 as u8);
            return Some(if (l.v131 != 0_i64) { 88 } else { 89 });
        }
        88 => {
            let _ = free(&[l.v121]);
            return Some(89);
        }
        89 => {
            return Some(90);
        }
        90 => {
            let _ = ((l.v4 as i64), (l.a2.wrapping_add(344_i64)));
            return Some(if (((l.v4 as i64).wrapping_add(80_i64)) != 0_i64) { 91 } else { 95 });
        }
        91 => {
            return Some(if ((l.v19 as i64) == 0_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(97);
        }
        93 => {
            return Some(94);
        }
        94 => {
            return Some(103);
        }
        95 => {
            return Some(if (((l.v19 as i64) & (if ((l.a2.wrapping_add(352_i64)) == 2_i64) { 1_i64 } else { 0_i64 })) == 0_i64) { 96 } else { 102 });
        }
        96 => {
            return Some(97);
        }
        97 => {
            l.v37 = l.v118;
            return Some(if (((l.v4 as i64).wrapping_add(82_i64)) == 0_i64) { 98 } else { 100 });
        }
        98 => {
            return Some(106);
        }
        99 => {
            return Some(100);
        }
        100 => {
            return Some(153);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(103);
        }
        103 => {
            l.v38 = malloc(&[16_i64]);
            return Some(if (l.v38 != 0_i64) { 104 } else { 309 });
        }
        104 => {
            let _ = (l.v38, 0_i64);
            let _ = (l.v128, 16_i64);
            let _ = ((l.v128.wrapping_add(8_i64)), l.v38);
            let _ = ((l.v128.wrapping_add(16_i64)), 16_i64);
            let _ = sub_b4eaa0(&[(l.a2.wrapping_add(376_i64)), 0_i64, 12_i64, l.v128]);
            let _ = ((l.v4 as i64), (l.a2.wrapping_add(344_i64)));
            l.v37 = l.v118;
            return Some(if (((l.v4 as i64).wrapping_add(82_i64)) == 0_i64) { 105 } else { 152 });
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(if (((l.v4 as i64).wrapping_add(81_i64)) == 0_i64) { 107 } else { 109 });
        }
        107 => {
            return Some(170);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            l.v45 = (l.a2.wrapping_add(432_i64));
            let _ = ((l.a2.wrapping_add(432_i64)), 0_i64);
            l.v46 = (l.a2.wrapping_add(400_i64));
            return Some(111);
        }
        111 => {
            return Some(if (0_i64 != 2_i64) { 112 } else { 113 });
        }
        112 => {
            let _ = sub_1a8e10(&[l.a1, l.a2, ((l.v4 as i64).wrapping_add(1_i64)), l.v37]);
            return Some(113);
        }
        113 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || ({ let _ = ({ l.v49 = 0_i64; (l.v49 as i64) }); ({ let _ = ({ l.v48 = _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]); (l.v48 as i64) }); ({ let _ = ({ l.v47 = (__OFSUB__(&[l.v49, l.v48]) != 0_i64); (l.v47 as i64) }); (l.v49 != l.v48) }) }) }))) { 114 } else { 115 });
        }
        114 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(115);
        }
        115 => {
            l.v50 = _InterlockedIncrement64(&[0_i64]);
            return Some(if (!((((if (l.v50 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v47 as i64)) | (if (l.v50 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64)) { 116 } else { 150 });
        }
        116 => {
            l.v51 = 0_i64;
            l.v52 = 0_i64;
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 117 } else { 118 });
        }
        117 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(118);
        }
        118 => {
            let _ = ((l.a2.wrapping_add(400_i64)), l.v51);
            let _ = ((l.a2.wrapping_add(408_i64)), l.v52);
            return Some(if ((l.v51.wrapping_add(((((l.v52.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) == 0_i64) { 119 } else { 124 });
        }
        119 => {
            return Some(if (_InterlockedDecrement64(&[l.v46]) == 0_i64) { 120 } else { 121 });
        }
        _ => None,
    }
}

// split-helper 4/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part3(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = sub_19bff20(&[(l.a2.wrapping_add(400_i64))]);
            return Some(121);
        }
        121 => {
            let _ = (l.v45, 1_i64);
            return Some(122);
        }
        122 => {
            l.v37 = l.v118;
            return Some(170);
        }
        123 => {
            return Some(124);
        }
        124 => {
            l.v122 = l.v46;
            l.v53 = ((l.a2.wrapping_add(400_i64)).wrapping_add((((((l.a2.wrapping_add(408_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            l.v55 = l.v54;
            let _ = ((l.a2.wrapping_add(416_i64)), l.v53);
            let _ = ((l.a2.wrapping_add(424_i64)), l.v54);
            return Some(125);
        }
        125 => {
            let _ = ({ let _ = l.ptr; ({ let _ = l.v53; l.v135 }) });
            l.v56 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) == -2_i64) { 126 } else { 130 });
        }
        126 => {
            let _ = (l.v45, 3_i64);
            return Some(127);
        }
        127 => {
            let _ = (l.v124, 3_i64);
            l.v92 = (3_i64 as i8);
            return Some(128);
        }
        128 => {
            let _ = (l.v140, (l.v92 as i64));
            return Some(306);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.v131 = (l.v128.wrapping_add(8_i64));
            l.v132 = l.v45;
            l.v81 = (l.ptr.wrapping_add(1_i64));
            l.v82 = ((l.v127 as i64).wrapping_add(0_i64));
            l.v83 = (l.a2.wrapping_add(416_i64));
            l.v84 = (l.a2.wrapping_add(424_i64));
            return Some(if (l.v84 != 0_i64) { 131 } else { 132 });
        }
        131 => {
            let _ = (l.a2.wrapping_add(416_i64));
            return Some(132);
        }
        132 => {
            return Some(if ((l.v84.wrapping_add(8_i64)) != 0_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = free(&[l.v83]);
            return Some(134);
        }
        134 => {
            l.v85 = 0_i64;
            return Some(if (l.v56 != -1_i64) { 135 } else { 136 });
        }
        135 => {
            l.v85 = l.v81;
            return Some(136);
        }
        136 => {
            l.v86 = 0_i64;
            return Some(if (l.v85 != 0_i64) { 137 } else { 138 });
        }
        137 => {
            l.v86 = l.v85;
            return Some(139);
        }
        138 => {
            l.v82 = 9_i64;
            return Some(139);
        }
        139 => {
            let _ = ((l.v141 as i64), l.v86);
            let _ = (((l.v141 as i64).wrapping_add(1_i64)), l.v82);
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v141 as i64));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_30d440(&[l.v128, 0_i64, l.ptr]);
            l.v87 = l.v128;
            l.v88 = ((if (l.v56 <= 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v89 = l.v131;
            return Some(if (!((l.v88 as i64) != 0_i64)) { 140 } else { 141 });
        }
        140 => {
            let _ = free(&[l.v81]);
            return Some(141);
        }
        141 => {
            l.v90 = _InterlockedDecrement64(&[l.v122]);
            l.v91 = l.v132;
            return Some(if (l.v90 == 0_i64) { 142 } else { 143 });
        }
        142 => {
            let _ = sub_19bff20(&[l.v122]);
            return Some(143);
        }
        143 => {
            l.v145 = (l.v89 as i128);
            let _ = (l.v91, 1_i64);
            return Some(if (l.v87 == -2_i64) { 144 } else { 146 });
        }
        144 => {
            return Some(127);
        }
        145 => {
            return Some(146);
        }
        146 => {
            l.v138 = ((l.v145 as i64) as i128);
            return Some(if (l.v87 != -1_i64) { 147 } else { 148 });
        }
        147 => {
            let _ = (l.v128, l.v87);
            let _ = ((l.v128.wrapping_add(8_i64)), (l.v138 as i64));
            let _ = sub_b4eaa0(&[(l.a2.wrapping_add(376_i64)), 0_i64, 13_i64, l.v128]);
            return Some(148);
        }
        148 => {
            return Some(122);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(151);
        }
        151 => {
            let _ = BUG(&[]);
            return Some(152);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(if (0_i64 != 2_i64) { 154 } else { 155 });
        }
        154 => {
            let _ = sub_1a8e10(&[l.a1, l.a2, ((l.v4 as i64).wrapping_add(1_i64)), l.v37]);
            return Some(155);
        }
        155 => {
            return Some(if (((0_i64 & 8_i64) != 0_i64) || ((0_i64 >= -16_i64) || ({ let _ = ({ l.v41 = 0_i64; (l.v41 as i64) }); ({ let _ = ({ l.v40 = _InterlockedCompareExchange64(&[0_i64, (0_i64.wrapping_add(16_i64)), 0_i64]); (l.v40 as i64) }); ({ let _ = ({ l.v39 = (__OFSUB__(&[l.v41, l.v40]) != 0_i64); (l.v39 as i64) }); (l.v41 != l.v40) }) }) }))) { 156 } else { 157 });
        }
        156 => {
            let _ = sub_1a1370(&[0_i64]);
            return Some(157);
        }
        157 => {
            l.v42 = _InterlockedIncrement64(&[0_i64]);
            return Some(if ((((if (l.v42 < 0_i64) { 1_i64 } else { 0_i64 }) ^ (l.v39 as i64)) | (if (l.v42 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 158 } else { 160 });
        }
        158 => {
            return Some(151);
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part4(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __OFSUB__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bff20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1a1370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v43 = 0_i64;
            l.v44 = 0_i64;
            return Some(if ((_InterlockedExchangeAdd64(&[0_i64, -16_i64]) & -14_i64) == 18_i64) { 161 } else { 162 });
        }
        161 => {
            let _ = sub_1a1100(&[0_i64]);
            return Some(162);
        }
        162 => {
            let _ = ({ let _ = (l.v136 as i64); (l.v43.wrapping_add(((((l.v44.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) });
            return Some(if ((l.v136 as i64) != -1_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = sub_b4eaa0(&[(l.a2.wrapping_add(376_i64)), 0_i64, 9_i64, (l.v136 as i64)]);
            return Some(164);
        }
        164 => {
            return Some(if (_InterlockedDecrement64(&[l.v43]) == 0_i64) { 165 } else { 166 });
        }
        165 => {
            let _ = sub_19bff20(&[l.v43]);
            return Some(166);
        }
        166 => {
            l.v37 = l.v118;
            return Some(if (((l.a2.wrapping_add(344_i64)).wrapping_add(81_i64)) != 0_i64) { 167 } else { 169 });
        }
        167 => {
            return Some(110);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v119 = l.v37;
            l.v57 = (l.a2.wrapping_add(344_i64));
            l.v58 = ((l.v57.wrapping_add(6_i64)) as u64);
            return Some(if ((((l.v58 as i64) & 8_i64) != 0_i64) || (((l.v58 as i64) >= -16_i64) || (({ l.v59 = ((l.v57.wrapping_add(6_i64)) as u64); (l.v59 as i64) }) != _InterlockedCompareExchange64(&[(l.v57.wrapping_add(6_i64)), ((l.v58 as i64).wrapping_add(16_i64)), (l.v58 as i64)])))) { 171 } else { 172 });
        }
        171 => {
            let _ = sub_1a1370(&[(l.v57.wrapping_add(6_i64))]);
            return Some(172);
        }
        172 => {
            l.v60 = ((l.v57.wrapping_add(9_i64)) as u64);
            l.v15 = (16_i64.wrapping_mul((l.v60 as i64)));
            return Some(if ((l.v60 as i64) == 0_i64) { 173 } else { 175 });
        }
        173 => {
            l.v5 = 8_i64;
            return Some(188);
        }
        174 => {
            return Some(175);
        }
        175 => {
            l.v61 = ((l.v57.wrapping_add(8_i64)) as u64);
            l.v62 = malloc(&[(16_i64.wrapping_mul((l.v57.wrapping_add(9_i64))))]);
            return Some(if (l.v62 == 0_i64) { 176 } else { 179 });
        }
        176 => {
            return Some(177);
        }
        177 => {
            let _ = sub_16c973(&[8_i64, l.v15]);
            return Some(178);
        }
        178 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(179);
        }
        179 => {
            l.v5 = l.v62;
            l.v63 = 0_i64;
            l.v64 = ((l.v60 as i64) as u64);
            return Some(180);
        }
        180 => {
            return Some(if (l.v15 == l.v63) { 181 } else { 183 });
        }
        181 => {
            return Some(187);
        }
        182 => {
            return Some(183);
        }
        183 => {
            l.v65 = (l.v61 as i64);
            l.v66 = ((l.v61 as i64).wrapping_add(8_i64));
            l.v67 = _InterlockedIncrement64(&[(l.v61 as i64)]);
            return Some(if ((((if (l.v67 < 0_i64) { 1_i64 } else { 0_i64 }) ^ __OFSUB__(&[l.v15, l.v63])) | (if (l.v67 == 0_i64) { 1_i64 } else { 0_i64 })) != 0_i64) { 184 } else { 186 });
        }
        184 => {
            return Some(151);
        }
        185 => {
            return Some(186);
        }
        186 => {
            l.v64 = (l.v64 as i64).wrapping_sub(1_i64) as u64;
            l.v61 = ((l.v61 as i64).wrapping_add(16_i64) as u64);
            let _ = ((l.v63.wrapping_add(l.v5)), l.v65);
            let _ = ((l.v63.wrapping_add((l.v5.wrapping_add(8_i64)))), l.v66);
            l.v63 = (l.v63 as i64).wrapping_add(16_i64);
            return Some(if ((l.v64 as i64) != 0_i64) { 180 } else { 187 });
        }
        187 => {
            return Some(188);
        }
        188 => {
            return Some(if ((_InterlockedExchangeAdd64(&[(l.v57.wrapping_add(6_i64)), -16_i64]) & -14_i64) == 18_i64) { 189 } else { 193 });
        }
        189 => {
            let _ = sub_1a1100(&[(l.v57.wrapping_add(6_i64))]);
            return Some(if ((l.v60 as i64) != 0_i64) { 190 } else { 192 });
        }
        190 => {
            return Some(195);
        }
        191 => {
            return Some(192);
        }
        192 => {
            return Some(204);
        }
        193 => {
            return Some(if ((l.v60 as i64) != 0_i64) { 194 } else { 203 });
        }
        194 => {
            return Some(195);
        }
        195 => {
            l.v68 = (l.v15.wrapping_add(l.v5));
            l.v69 = l.v5;
            return Some(196);
        }
        196 => {
            let _ = ({ let _ = (l.v69.wrapping_add((((((l.v69.wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = (l.a2.wrapping_add(352_i64)); ({ let _ = (l.a2.wrapping_add(360_i64)); ({ let _ = (l.a2.wrapping_add(368_i64)); (l.a2.wrapping_add(376_i64)) }) }) }) });
            l.v69 = (l.v69 as i64).wrapping_add(16_i64);
            return Some(if (l.v69 != l.v68) { 196 } else { 197 });
        }
        197 => {
            l.v70 = (l.a2.wrapping_add(376_i64));
            l.v139 = ((l.a2.wrapping_add(384_i64)) as i128);
            l.v71 = l.v5;
            return Some(198);
        }
        198 => {
            return Some(if (_InterlockedDecrement64(&[l.v71]) == 0_i64) { 199 } else { 200 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part5(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6c9bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7117d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_712f50 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            l.v71 = (l.v71 as i64).wrapping_add(2_i64);
            l.v60 = (l.v60 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v60 as i64) != 0_i64) { 198 } else { 201 });
        }
        201 => {
            let _ = free(&[l.v5]);
            return Some(205);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(204);
        }
        204 => {
            l.v70 = (l.a2.wrapping_add(376_i64));
            l.v139 = ((l.a2.wrapping_add(384_i64)) as i128);
            return Some(205);
        }
        205 => {
            l.v144 = ((l.v139 as i64) as i128);
            let _ = (l.v124, 1_i64);
            return Some(if (l.v70 == -1_i64) { 206 } else { 208 });
        }
        206 => {
            l.v92 = (3_i64 as i8);
            return Some(128);
        }
        207 => {
            return Some(208);
        }
        208 => {
            l.v75 = ((l.a2.wrapping_add(256_i64)) as u64);
            let _ = ((l.a2.wrapping_add(256_i64)), l.v70);
            let _ = ((l.a2.wrapping_add(264_i64)), (l.v144 as i64));
            let _ = sub_7117d0(&[l.v133]);
            let _ = ((l.a2.wrapping_add(281_i64)), 0_i64);
            l.v73 = (l.a2.wrapping_add(240_i64));
            // field: ClientManagerFuture::saved_params ([u8; 240] @ +248)
            l.v74 = (l.a2.wrapping_add(248_i64));
            l.v77 = (l.a2.wrapping_add(224_i64));
            return Some(if ((l.a2.wrapping_add(208_i64)) == -1_i64) { 209 } else { 210 });
        }
        209 => {
            l.v76 = 0_i64;
            return Some(211);
        }
        210 => {
            l.v76 = (l.a2.wrapping_add(216_i64));
            return Some(211);
        }
        211 => {
            l.v7 = l.v119;
            l.v93 = ((l.a2.wrapping_add(168_i64)) as i128);
            l.v94 = l.v133;
            let _ = ((l.v133.wrapping_add(16_i64)), (l.a2.wrapping_add(184_i64)));
            let _ = (l.v94, (l.v93 as i64));
            let _ = ((l.a2.wrapping_add(312_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(320_i64)), l.v74);
            let _ = ((l.a2.wrapping_add(328_i64)), (l.v75 as i64));
            let _ = ((l.a2.wrapping_add(336_i64)), l.v76);
            let _ = ((l.a2.wrapping_add(344_i64)), l.v77);
            l.v123 = (l.a2.wrapping_add(2032_i64));
            let _ = ((l.a2.wrapping_add(2032_i64)), 0_i64);
            return Some(212);
        }
        212 => {
            l.v120 = l.v7;
            l.v72 = (l.a2.wrapping_add(352_i64));
            let _ = ((l.a2.wrapping_add(368_i64)), (l.a2.wrapping_add(304_i64)));
            let _ = ((l.a2.wrapping_add(352_i64)), (l.a2.wrapping_add(288_i64)));
            let _ = ((l.a2.wrapping_add(376_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(384_i64)), l.v74);
            let _ = ((l.a2.wrapping_add(392_i64)), (l.v75 as i64));
            let _ = ((l.a2.wrapping_add(400_i64)), l.v76);
            let _ = ((l.a2.wrapping_add(408_i64)), l.v77);
            let _ = ((l.a2.wrapping_add(416_i64)), 4643985272004935680_i64);
            let _ = ((l.a2.wrapping_add(496_i64)), 3_i64);
            l.v125 = (l.a2.wrapping_add(504_i64));
            let _ = ((l.a2.wrapping_add(504_i64)), 0_i64);
            l.v78 = (3_i64 as i32);
            l.v79 = 4643985272004935680_i64;
            return Some(213);
        }
        213 => {
            let _ = ((l.a2.wrapping_add(440_i64)), ((l.v72.wrapping_add(1_i64)).wrapping_add(0_i64)));
            let _ = ((l.a2.wrapping_add(424_i64)), _mm_loadu_si128(&[l.v72]));
            let _ = ((l.a2.wrapping_add(448_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(456_i64)), l.v74);
            let _ = ((l.a2.wrapping_add(464_i64)), (l.v75 as i64));
            let _ = ((l.a2.wrapping_add(472_i64)), l.v76);
            let _ = ((l.a2.wrapping_add(480_i64)), l.v77);
            let _ = ((l.a2.wrapping_add(500_i64)), (l.v78 as i64));
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.a2.wrapping_add(488_i64)), l.v79);
            return Some(214);
        }
        214 => {
            return Some(if true { 215 } else { 282 });
        }
        215 => {
            l.v95 = ((l.a2.wrapping_add(424_i64)) as u32);
            return Some(if ((l.v95 as i64) >= 10_i64) { 216 } else { 225 });
        }
        216 => {
            return Some(if ((l.v95 as i64) == 10_i64) { 217 } else { 218 });
        }
        217 => {
            l.v106 = ((l.a2.wrapping_add(425_i64)) as i32);
            let _ = ((l.v128.wrapping_add(3_i64)), (l.a2.wrapping_add(428_i64)));
            let _ = (l.v128, (l.v106 as i64));
            l.v5 = (l.a2.wrapping_add(432_i64));
            l.v75 = ((l.a2.wrapping_add(440_i64)) as u64);
            return Some(224);
        }
        218 => {
            l.v75 = ((l.a2.wrapping_add(440_i64)) as u64);
            l.v5 = 1_i64;
            return Some(if ((l.v75 as i64) != 0_i64) { 219 } else { 223 });
        }
        219 => {
            l.v107 = (l.a2.wrapping_add(432_i64));
            l.v108 = malloc(&[(l.a2.wrapping_add(440_i64))]);
            return Some(if (l.v108 == 0_i64) { 220 } else { 222 });
        }
        220 => {
            l.v117 = (sub_16c973(&[1_i64, (l.v75 as i64)]) as f64);
            l._ret = (sub_712f50(&[(l.v117 as i64)]) as i8);
            return None;
        }
        221 => {
            return Some(222);
        }
        222 => {
            l.v5 = l.v108;
            let _ = memcpy(&[l.v108, l.v107, (l.v75 as i64)]);
            return Some(223);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(225);
        }
        225 => {
            let _ = (((l.v138 as i64).wrapping_add(3_i64)), (l.v128.wrapping_add(3_i64)));
            l.v138 = ((((((l.v138 as i64) >> 32) << 32) | ((l.v128 as u32) as i64))) as i128);
            l.v96 = (l.a2.wrapping_add(480_i64));
            let _ = ((l.a2.wrapping_add(512_i64)), (l.v95 as i64));
            l.v97 = (((l.v138 as i64).wrapping_add(3_i64)) as i32);
            let _ = ((l.a2.wrapping_add(513_i64)), (l.v138 as i64));
            let _ = ((l.a2.wrapping_add(516_i64)), (l.v97 as i64));
            let _ = ((l.a2.wrapping_add(520_i64)), l.v5);
            let _ = ((l.a2.wrapping_add(528_i64)), (l.v75 as i64));
            l.v98 = ((l.a2.wrapping_add(464_i64)) as i128);
            let _ = ((l.a2.wrapping_add(536_i64)), (l.a2.wrapping_add(448_i64)));
            let _ = ((l.a2.wrapping_add(552_i64)), (l.v98 as i64));
            let _ = ((l.a2.wrapping_add(568_i64)), l.v96);
            let _ = ((l.a2.wrapping_add(2024_i64)), 0_i64);
            return Some(226);
        }
        226 => {
            let _ = sub_6c9bc0(&[l.v128, (l.a2.wrapping_add(512_i64)), l.v135]);
            l.v99 = l.v128;
            return Some(if (l.v128 == -2_i64) { 227 } else { 230 });
        }
        227 => {
            l.v109 = (3_i64 as i8);
            return Some(228);
        }
        228 => {
            let _ = (l.v125, (l.v109 as i64));
            let _ = (l.v123, 3_i64);
            l.v92 = (4_i64 as i8);
            return Some(128);
        }
        229 => {
            return Some(230);
        }
        230 => {
            l.v137 = ((l.v129 as i64) as i128);
            l.v136 = ((l.v128.wrapping_add(8_i64)) as i128);
            l.v139 = ((l.v130 as i64) as i128);
            return Some(if ((l.a2.wrapping_add(2024_i64)) == 3_i64) { 231 } else { 237 });
        }
        231 => {
            let _ = sub_5e8e10(&[(l.a2.wrapping_add(600_i64))]);
            l.v100 = 584_i64;
            return Some(if ((l.a2.wrapping_add(576_i64)) == 0_i64) { 232 } else { 234 });
        }
        232 => {
            return Some(243);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(235);
        }
        235 => {
            let _ = free(&[(l.a2.wrapping_add(l.v100))]);
            return Some(243);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(if (((l.a2.wrapping_add(2024_i64)) == 0_i64) && ((l.a2.wrapping_add(512_i64)) >= 11_i64)) { 238 } else { 242 });
        }
        238 => {
            l.v100 = 520_i64;
            return Some(if ((l.a2.wrapping_add(528_i64)) != 0_i64) { 239 } else { 241 });
        }
        239 => {
            return Some(235);
        }
        _ => None,
    }
}

// split-helper 7/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part6(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bf9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19bfb10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d3120 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_626590 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(242);
        }
        242 => {
            return Some(243);
        }
        243 => {
            return Some(if (l.v99 == -1_i64) { 244 } else { 246 });
        }
        244 => {
            return Some(282);
        }
        245 => {
            return Some(246);
        }
        246 => {
            let _ = ((l.a2.wrapping_add(512_i64)), l.v99);
            l.v101 = (_mm_load_si128(&[(l.v137 as i64)]) as i128);
            let _ = ((l.a2.wrapping_add(520_i64)), (l.v136 as i64));
            let _ = ((l.a2.wrapping_add(536_i64)), (l.v101 as i64));
            let _ = ((l.a2.wrapping_add(552_i64)), (l.v139 as i64));
            return Some(if (((l.a2.wrapping_add(500_i64)) == 0_i64) || ((((({ l.v102 = ((l.a2.wrapping_add(560_i64)) as i32); (l.v102 as i64) }).wrapping_sub(500_i64)) > 24_i64) || ({ let _ = ({ l.v103 = (20971549_i64 as i32); (l.v103 as i64) }); (!(_bittest(&[(l.v103 as i64), ((l.v102 as i64).wrapping_sub(500_i64))]) != 0_i64)) })) && ((l.v102 as i64) != 408_i64))) { 247 } else { 252 });
        }
        247 => {
            l.v127 = ((l.v137 as i64) as i128);
            let _ = (l.ptr, (l.v136 as i64));
            l.v141 = ((l.v139 as i64) as i128);
            return Some(if ((l.a2.wrapping_add(424_i64)) < 11_i64) { 248 } else { 250 });
        }
        248 => {
            return Some(288);
        }
        249 => {
            return Some(250);
        }
        250 => {
            return Some(284);
        }
        251 => {
            return Some(252);
        }
        252 => {
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            l.a3 = ((l.a2.wrapping_add(488_i64)) as f64);
            let _ = ((l.a2.wrapping_add(568_i64)), (l.a3 as i64));
            let _ = ((l.a2.wrapping_add(680_i64)), 0_i64);
            return Some(253);
        }
        253 => {
            return Some(if (sub_626590(&[(l.a3 as i64)]) != 0_i64) { 254 } else { 256 });
        }
        254 => {
            l.v109 = (4_i64 as i8);
            return Some(228);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(if ((l.a2.wrapping_add(680_i64)) == 3_i64) { 257 } else { 269 });
        }
        257 => {
            let _ = sub_19d3120(&[(l.a2.wrapping_add(576_i64))]);
            return Some(if ((l.a2.wrapping_add(576_i64)) != 0_i64) { 258 } else { 261 });
        }
        258 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(584_i64))]) == 0_i64) { 259 } else { 260 });
        }
        259 => {
            let _ = sub_19bfb10(&[(l.a2.wrapping_add(584_i64))]);
            return Some(260);
        }
        260 => {
            return Some(264);
        }
        261 => {
            return Some(if (_InterlockedDecrement64(&[(l.a2.wrapping_add(584_i64))]) == 0_i64) { 262 } else { 263 });
        }
        262 => {
            let _ = sub_19bf9c0(&[(l.a2.wrapping_add(584_i64))]);
            return Some(263);
        }
        263 => {
            return Some(264);
        }
        264 => {
            return Some(if ((l.a2.wrapping_add(592_i64)) != 0_i64) { 265 } else { 268 });
        }
        265 => {
            // field: ClientManagerFuture::host_str (String @ +632)
            l.v104 = (l.a2.wrapping_add(632_i64));
            return Some(if (l.v104 != 0_i64) { 266 } else { 267 });
        }
        266 => {
            let _ = (l.a2.wrapping_add(640_i64));
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            return Some(269);
        }
        269 => {
            let _ = (((l.a2.wrapping_add(500_i64)).wrapping_neg()).wrapping_neg());
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.a2.wrapping_add(488_i64)), ((l.a2.wrapping_add(488_i64)).wrapping_add((l.a2.wrapping_add(488_i64)))));
            return Some(if ((l.a2.wrapping_add(512_i64)) != 0_i64) { 270 } else { 271 });
        }
        270 => {
            let _ = free(&[(l.a2.wrapping_add(520_i64))]);
            return Some(271);
        }
        271 => {
            l.v75 = ((l.a2.wrapping_add(544_i64)) as u64);
            l.v5 = (l.a2.wrapping_add(552_i64));
            return Some(if (l.v5 != 0_i64) { 272 } else { 279 });
        }
        272 => {
            l.v105 = ((l.v75 as i64).wrapping_add(32_i64));
            return Some(273);
        }
        273 => {
            return Some(if ((l.v105.wrapping_sub(4_i64)) != 0_i64) { 274 } else { 275 });
        }
        274 => {
            let _ = free(&[(l.v105.wrapping_sub(3_i64))]);
            return Some(275);
        }
        275 => {
            return Some(if ((l.v105.wrapping_sub(1_i64)) != 0_i64) { 276 } else { 277 });
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v105 = (l.v105 as i64).wrapping_add(6_i64);
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v5 != 0_i64) { 273 } else { 278 });
        }
        278 => {
            return Some(279);
        }
        279 => {
            return Some(if ((l.a2.wrapping_add(536_i64)) != 0_i64) { 280 } else { 281 });
        }
        _ => None,
    }
}

// split-helper 8/8 | addr=0x711b70 | source=crates/kr-net/src/http.rs:236 | blocks=280..313
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_711b70_part7(l: &mut Locals711B70, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_7115e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_711910 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = free(&[(l.v75 as i64)]);
            return Some(281);
        }
        281 => {
            return Some(214);
        }
        282 => {
            l.v127 = ((l.v137 as i64) as i128);
            let _ = (l.ptr, (l.v136 as i64));
            return Some(if ((l.a2.wrapping_add(424_i64)) >= 11_i64) { 283 } else { 287 });
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((l.a2.wrapping_add(440_i64)) != 0_i64) { 285 } else { 286 });
        }
        285 => {
            let _ = free(&[(l.a2.wrapping_add(432_i64))]);
            return Some(286);
        }
        286 => {
            return Some(287);
        }
        287 => {
            return Some(288);
        }
        288 => {
            l.v111 = l.v134;
            let _ = (l.v134, l.v99);
            l.v112 = (_mm_load_si128(&[(l.v127 as i64)]) as i128);
            let _ = ((l.v111.wrapping_add(1_i64)), l.ptr);
            let _ = ((l.v111.wrapping_add(3_i64)), (l.v112 as i64));
            let _ = ((l.v111.wrapping_add(5_i64)), (l.v141 as i64));
            let _ = ((l.a2.wrapping_add(504_i64)), 1_i64);
            let _ = sub_711910(&[l.v72]);
            let _ = ((l.a2.wrapping_add(2032_i64)), 1_i64);
            l.v113 = (l.a2.wrapping_add(264_i64));
            l.v114 = (l.a2.wrapping_add(272_i64));
            return Some(if (l.v114 != 0_i64) { 289 } else { 296 });
        }
        289 => {
            l.v115 = (l.v113.wrapping_add(4_i64));
            return Some(290);
        }
        290 => {
            return Some(if ((l.v115.wrapping_sub(4_i64)) != 0_i64) { 291 } else { 292 });
        }
        291 => {
            let _ = free(&[(l.v115.wrapping_sub(3_i64))]);
            return Some(292);
        }
        292 => {
            return Some(if ((l.v115.wrapping_sub(1_i64)) != 0_i64) { 293 } else { 294 });
        }
        293 => {
            return Some(294);
        }
        294 => {
            l.v115 = (l.v115 as i64).wrapping_add(6_i64);
            l.v114 = (l.v114 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v114 != 0_i64) { 290 } else { 295 });
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if ((l.a2.wrapping_add(256_i64)) != 0_i64) { 297 } else { 298 });
        }
        297 => {
            let _ = free(&[l.v113]);
            return Some(298);
        }
        298 => {
            return Some(if ((l.a2.wrapping_add(232_i64)) != 0_i64) { 299 } else { 300 });
        }
        299 => {
            let _ = free(&[(l.a2.wrapping_add(240_i64))]);
            return Some(300);
        }
        300 => {
            return Some(if ((l.a2.wrapping_add(208_i64)) > 0_i64) { 301 } else { 302 });
        }
        301 => {
            let _ = free(&[(l.a2.wrapping_add(216_i64))]);
            return Some(302);
        }
        302 => {
            let _ = ((l.a2.wrapping_add(281_i64)), 0_i64);
            l.v116 = l.v134;
            let _ = ((l.a2.wrapping_add(280_i64)), 1_i64);
            return Some(if (l.v116 != -2_i64) { 303 } else { 305 });
        }
        303 => {
            let _ = sub_7115e0(&[l.v120]);
            l.result = (1_i64 as i8);
            return Some(307);
        }
        304 => {
            return Some(305);
        }
        305 => {
            return Some(306);
        }
        306 => {
            let _ = (l.v134, -2_i64);
            l.result = (3_i64 as i8);
            return Some(307);
        }
        307 => {
            let _ = ((l.a2.wrapping_add(2040_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            let _ = sub_16c973(&[1_i64, 16_i64]);
            return Some(311);
        }
        311 => {
            let _ = sub_16c973(&[8_i64, 288_i64]);
            return Some(61);
        }
        312 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x711b70 | size=5084B | source=crates/kr-net/src/http.rs:236
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_711b70(mut a1: i64, mut a2: i64, mut a3: f64, mut a4: i64) -> i8 {
    let mut l = Locals711B70 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i128,
        v102: 0_i32,
        v103: 0_i32,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i32,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i8,
        v11: 0_i64,
        v111: 0_i64,
        v112: 0_i128,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0.0_f64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_u64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v127: 0_i128,
        v128: 0_i64,
        v129: 0_i128,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i128,
        v137: 0_i128,
        v138: 0_i128,
        v139: 0_i128,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i128,
        v142: 0_i128,
        v143: 0_i64,
        v144: 0_i128,
        v145: 0_i128,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_u64,
        v19: 0_u8,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i128,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i64,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_u64,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: false,
        v4: 0_u128,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: false,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_u64,
        v59: 0_u64,
        v60: 0_u64,
        v61: 0_u64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_u64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_i64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_u64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i32,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i32,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i64,
        v86: 0_i64,
        v87: 0_i64,
        v88: false,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i8,
        v93: 0_i128,
        v94: 0_i64,
        v95: 0_u32,
        v96: 0_i64,
        v97: 0_i32,
        v98: 0_i128,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_711b70_part0(&mut l, _pc),
            1 => sub_711b70_part1(&mut l, _pc),
            2 => sub_711b70_part2(&mut l, _pc),
            3 => sub_711b70_part3(&mut l, _pc),
            4 => sub_711b70_part4(&mut l, _pc),
            5 => sub_711b70_part5(&mut l, _pc),
            6 => sub_711b70_part6(&mut l, _pc),
            7 => sub_711b70_part7(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=210 | chunks=6
#[allow(dead_code)]
struct LocalsCD3BFE {
    a1: i64,
    a2: i64,
    a3: i64,
    v10: i64,
    v100: i64,
    v101: bool,
    v102: f64,
    v103: f64,
    v104: i64,
    v105: u64,
    v106: i8,
    v107: i64,
    v108: i64,
    v109: u64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: u64,
    v113: i64,
    v114: i32,
    v115: u64,
    v116: i64,
    v117: i128,
    v12: bool,
    v121: i64,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: i64,
    v126: i8,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v134: i64,
    v135: i64,
    v136: i64,
    v137: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v143: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i128,
    v149: i64,
    v15: i128,
    v150: i128,
    v151: i128,
    v152: i128,
    v153: i64,
    v154: i128,
    v155: i64,
    v156: i128,
    v157: i128,
    v158: i128,
    v159: i128,
    v16: i64,
    v160: i128,
    v161: i128,
    v162: i64,
    v17: i64,
    v18: i64,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i8,
    v27: i8,
    v28: i64,
    v29: i64,
    v3: i64,
    v30: i64,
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
    v40: i32,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v45: i64,
    v46: i64,
    v47: i32,
    v48: i64,
    v49: i64,
    v5: u64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: i64,
    v74: i64,
    v75: i64,
    v76: i64,
    v77: i128,
    v78: i64,
    v79: i64,
    v8: u64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: u32,
    v85: i64,
    v86: i8,
    v87: bool,
    v88: i8,
    v89: i8,
    v9: i64,
    v90: i8,
    v91: i8,
    v92: i128,
    v93: i128,
    v94: u8,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part0(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            // _BOOL8 v118;
            l.v3 = l.a2;
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 0_i64) { 1 } else { 43 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(2040_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            l.v147 = (l.a2.wrapping_add(280_i64));
            l.v4 = (l.a2.wrapping_add(72_i64));
            return Some(match (l.a2.wrapping_add(280_i64)) {
                0_i64 => 5, /* unrecovered variant at 0xcd3bfe */
                1_i64 => 7, /* unrecovered variant at 0xcd3bfe */
                2_i64 => 8, /* unrecovered variant at 0xcd3bfe */
                3_i64 => 10, /* unrecovered variant at 0xcd3bfe */
                4_i64 => 22, /* unrecovered variant at 0xcd3bfe */
                _ => 41, /* unrecovered default arm at 0xcd3bfe */
            });
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v5 = ((l.a2.wrapping_add(144_i64)) as u64);
            l.v6 = (l.a2.wrapping_add(152_i64));
            l.v7 = (l.a2.wrapping_add(160_i64));
            return Some(44);
        }
        6 => {
            return Some(7);
        }
        7 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(8);
        }
        8 => {
            return Some(9);
        }
        9 => {
            let _ = BUG(&[]);
            return Some(10);
        }
        10 => {
            l.v136 = (l.a2.wrapping_add(288_i64));
            l.v129 = (l.a2.wrapping_add(72_i64));
            l.v134 = (l.a2.wrapping_add(441_i64));
            return Some(if ((l.a2.wrapping_add(441_i64)) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l.v15 = (_mm_loadu_si128(&[(l.a2.wrapping_add(312_i64))]) as i128);
            l.v13 = (l.a2.wrapping_add(328_i64));
            l.v14 = (l.a2.wrapping_add(336_i64));
            l.v126 = ((l.a2.wrapping_add(440_i64)) as i8);
            return Some(45);
        }
        12 => {
            return Some(13);
        }
        13 => {
            return Some(if ((l.a2.wrapping_add(441_i64)) != 3_i64) { 14 } else { 15 });
        }
        14 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(15);
        }
        15 => {
            l.v31 = (l.a2.wrapping_add(432_i64));
            l.v32 = (l.a2.wrapping_add(400_i64));
            return Some(if ((l.a2.wrapping_add(432_i64)) == 0_i64) { 16 } else { 18 });
        }
        16 => {
            return Some(69);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(if ((l.a2.wrapping_add(432_i64)) != 3_i64) { 19 } else { 20 });
        }
        19 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(20);
        }
        20 => {
            l.v35 = (l.a2.wrapping_add(416_i64));
            l.v37 = (l.v3.wrapping_add(424_i64));
            return Some(41);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v40 = ((l.a2.wrapping_add(2032_i64)) as i32);
            l.v137 = (l.a2.wrapping_add(288_i64));
            l.v129 = (l.a2.wrapping_add(72_i64));
            l.v145 = (l.a2.wrapping_add(2032_i64));
            return Some(if ((l.v40 as i64) != 0_i64) { 23 } else { 39 });
        }
        23 => {
            return Some(if ((l.v40 as i64) == 3_i64) { 24 } else { 38 });
        }
        24 => {
            l.v144 = (l.a2.wrapping_add(504_i64));
            return Some(match (l.a2.wrapping_add(504_i64)) {
                0_i64 => 26, /* unrecovered variant at 0xcd3bfe */
                1_i64 => 28, /* unrecovered variant at 0xcd3bfe */
                2_i64 => 29, /* unrecovered variant at 0xcd3bfe */
                3_i64 => 31, /* unrecovered variant at 0xcd3bfe */
                4_i64 => 36, /* unrecovered variant at 0xcd3bfe */
                _ => 37, /* unrecovered default arm at 0xcd3bfe */
            });
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v41 = l.a2;
            l.v42 = (l.a2.wrapping_add(376_i64));
            l.v43 = (l.a2.wrapping_add(384_i64));
            l.v44 = (l.a2.wrapping_add(392_i64));
            l.v45 = (l.a2.wrapping_add(400_i64));
            l.v46 = (l.a2.wrapping_add(408_i64));
            l.v47 = ((l.a2.wrapping_add(496_i64)) as i32);
            l.v48 = (l.a2.wrapping_add(416_i64));
            l.v49 = (l.a2.wrapping_add(352_i64));
            return Some(97);
        }
        27 => {
            return Some(28);
        }
        28 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(29);
        }
        29 => {
            return Some(9);
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v142 = (l.a2.wrapping_add(2024_i64));
            return Some(if ((l.a2.wrapping_add(2024_i64)) != 0_i64) { 32 } else { 35 });
        }
        32 => {
            return Some(if ((l.a2.wrapping_add(2024_i64)) == 3_i64) { 33 } else { 34 });
        }
        33 => {
            let _ = JUMPOUT(&[13453013_i64]);
            return Some(34);
        }
        34 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(35);
        }
        35 => {
            let _ = JUMPOUT(&[13453113_i64]);
            return Some(36);
        }
        36 => {
            let _ = JUMPOUT(&[13452940_i64]);
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(39);
        }
        39 => {
            l.v41 = l.a2;
            l.v42 = (l.a2.wrapping_add(312_i64));
            l.v43 = (l.a2.wrapping_add(320_i64));
            l.v44 = (l.a2.wrapping_add(328_i64));
            l.v45 = (l.a2.wrapping_add(336_i64));
            l.v46 = (l.a2.wrapping_add(344_i64));
            l.v63 = (l.a2.wrapping_add(288_i64));
            return Some(96);
        }
        _ => None,
    }
}

// split-helper 2/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part1(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_162a2e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b49f90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4d320 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54bf = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54fd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5543 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5592 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0d84 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(41);
        }
        41 => {
            return Some(71);
        }
        42 => {
            return Some(43);
        }
        43 => {
            l.v5 = ((l.a2.wrapping_add(48_i64)) as u64);
            l.v6 = (l.a2.wrapping_add(56_i64));
            l.v7 = (l.a2.wrapping_add(64_i64));
            l.v4 = (l.a2.wrapping_add(72_i64));
            let _ = ((l.a2.wrapping_add(72_i64)), l.a2);
            let _ = ((l.a2.wrapping_add(88_i64)), (l.a2.wrapping_add(16_i64)));
            let _ = ((l.a2.wrapping_add(96_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(120_i64)), (l.a2.wrapping_add(24_i64)));
            let _ = ((l.a2.wrapping_add(136_i64)), (l.a2.wrapping_add(40_i64)));
            let _ = ((l.a2.wrapping_add(144_i64)), (l.v5 as i64));
            let _ = ((l.a2.wrapping_add(152_i64)), l.v6);
            let _ = ((l.a2.wrapping_add(160_i64)), l.v7);
            l.v147 = (l.a2.wrapping_add(280_i64));
            let _ = ((l.a2.wrapping_add(280_i64)), 0_i64);
            return Some(44);
        }
        44 => {
            let _ = ((l.a2.wrapping_add(281_i64)), 1_i64);
            l.v8 = ((l.a2.wrapping_add(168_i64)) as u64);
            let _ = ((l.a2.wrapping_add(168_i64)), (l.a2.wrapping_add(120_i64)));
            let _ = ((l.a2.wrapping_add(184_i64)), (l.a2.wrapping_add(136_i64)));
            l.v9 = (l.a2.wrapping_add(192_i64));
            let _ = ((l.a2.wrapping_add(192_i64)), l.v6);
            let _ = ((l.a2.wrapping_add(200_i64)), l.v7);
            let _ = ((l.a2.wrapping_add(208_i64)), l.v4);
            l.v129 = l.v4;
            let _ = ((l.a2.wrapping_add(224_i64)), (l.v4.wrapping_add(16_i64)));
            l.v149 = (l.a2.wrapping_add(112_i64));
            l.v148 = ((l.a2.wrapping_add(96_i64)) as i128);
            let _ = sub_b49f90(&[l.v141, (l.v5 as i64)]);
            let _ = ((l.v143.wrapping_add(0_i64)), l.v141);
            let _ = ((l.v143.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v143.wrapping_add(2_i64)), l.v9);
            let _ = ((l.v143.wrapping_add(3_i64)), 0_i64);
            let _ = sub_cd549c(&[(l.v152 as i64), 0_i64, l.v143]);
            let _ = sub_3f795d(&[l.v141, (l.v141.wrapping_add(4_i64))]);
            // field: ClientManagerFuture::saved_params ([u8; 240] @ +248)
            let _ = ((l.a2.wrapping_add(248_i64)), l.v153);
            let _ = ((l.a2.wrapping_add(232_i64)), (l.v152 as i64));
            l.v3 = l.a2;
            l.v10 = sub_cd54ad(&[(l.a2.wrapping_add(208_i64))]);
            l.v12 = ((if ((l.v10 != 0_i64) && (l.v11 != 0_i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v13 = (l.a2.wrapping_add(192_i64));
            l.v14 = (l.a2.wrapping_add(200_i64));
            l.v136 = (l.a2.wrapping_add(288_i64));
            let _ = ((l.a2.wrapping_add(288_i64)), (l.v148 as i64));
            let _ = ((l.a2.wrapping_add(304_i64)), l.v149);
            let _ = ((l.a2.wrapping_add(312_i64)), (l.v5 as i64));
            let _ = ((l.a2.wrapping_add(320_i64)), (l.v8 as i64));
            let _ = ((l.a2.wrapping_add(328_i64)), l.v13);
            let _ = ((l.a2.wrapping_add(336_i64)), l.v14);
            l.v126 = ((l.v12 as i64) as i8);
            let _ = ((l.a2.wrapping_add(440_i64)), (l.v12 as i64));
            l.v134 = (l.a2.wrapping_add(441_i64));
            let _ = ((l.a2.wrapping_add(441_i64)), 0_i64);
            l.v15 = (_mm_unpacklo_epi64(&[(l.v5 as i64), (l.v8 as i64)]) as i128);
            return Some(45);
        }
        45 => {
            let _ = ((l.v3.wrapping_add(344_i64)), (l.v15 as i64));
            let _ = ((l.v3.wrapping_add(360_i64)), l.v13);
            let _ = ((l.v3.wrapping_add(368_i64)), l.v14);
            l.v16 = (l.v3.wrapping_add(288_i64));
            l.v17 = (l.v3.wrapping_add(296_i64));
            l.v130 = (l.v3.wrapping_add(304_i64));
            let _ = ((l.v3.wrapping_add(376_i64)), sub_cd54bf(&[6_i64, 8_i64, 48_i64]));
            let _ = ((l.v3.wrapping_add(384_i64)), l.v18);
            let _ = ((l.v3.wrapping_add(392_i64)), 0_i64);
            let _ = sub_cd54fd(&[l.v143, 0_i64, 6_i64]);
            let _ = sub_cd54fd(&[(l.v143.wrapping_add(3_i64)), 0_i64, 16_i64]);
            l.v121 = (l.v3.wrapping_add(376_i64));
            let _ = sub_cd5543(&[(l.v3.wrapping_add(376_i64)), l.v143]);
            return Some(if (l.v16 != -1_i64) { 46 } else { 54 });
        }
        46 => {
            l.v19 = (48_i64.wrapping_mul(l.v130));
            let _ = ((l.v143.wrapping_add(0_i64)), l.v17);
            let _ = ((l.v143.wrapping_add(2_i64)), l.v16);
            l.v131 = (l.v17.wrapping_add((6_i64.wrapping_mul(l.v130))));
            let _ = ((l.v143.wrapping_add(3_i64)), l.v131);
            l.v20 = (l.v17.wrapping_add(6_i64));
            return Some(47);
        }
        47 => {
            return Some(if (l.v19 != 0_i64) { 48 } else { 52 });
        }
        48 => {
            l.v21 = l.v17;
            return Some(if (l.v17 == -1_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(53);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v22 = (l.v17.wrapping_add(1_i64));
            l.v23 = (l.v17.wrapping_add(2_i64));
            let _ = ((l.v141.wrapping_add(8_i64)), (l.v17.wrapping_add(5_i64)));
            let _ = (l.v141, _mm_loadu_si128(&[(l.v17.wrapping_add(3_i64))]));
            let _ = sub_b4eaa0(&[l.v121, l.v22, l.v23, l.v141]);
            let _ = sub_3f795d(&[l.v21, l.v22]);
            l.v20 = (l.v20 as i64).wrapping_add(48_i64);
            l.v19 = (l.v19 as i64).wrapping_sub(48_i64);
            l.v17 = (l.v17 as i64).wrapping_add(6_i64);
            return Some(47);
        }
        52 => {
            l.v20 = l.v131;
            return Some(53);
        }
        53 => {
            let _ = ((l.v143.wrapping_add(1_i64)), l.v20);
            let _ = sub_eb0d84(&[]);
            return Some(54);
        }
        54 => {
            l.v3 = l.a2;
            l.v24 = (l.a2.wrapping_add(344_i64));
            l.v25 = l.v24;
            return Some(if ((l.v24.wrapping_add(80_i64)) != 0_i64) { 55 } else { 56 });
        }
        55 => {
            l.v26 = ((l.v126 as i64) as i8);
            return Some(59);
        }
        56 => {
            l.v27 = (sub_cd5592(&[(l.a2.wrapping_add(352_i64)), 0_i64]) as i8);
            l.v26 = (0_i64 as i8);
            return Some(if ((l.v27 as i64) != 0_i64) { 57 } else { 58 });
        }
        57 => {
            l.v26 = ((l.v126 as i64) as i8);
            return Some(58);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(if ((l.v26 as i64) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = sub_cd54fd(&[l.v143, 0_i64, 16_i64]);
            let _ = sub_b4eaa0(&[l.v121, 0_i64, 12_i64, l.v143]);
            l.v25 = (l.a2.wrapping_add(344_i64));
            return Some(61);
        }
        61 => {
            return Some(if ((l.v25.wrapping_add(82_i64)) != 0_i64) { 62 } else { 65 });
        }
        62 => {
            l.v28 = sub_b4d320(&[]);
            l.v30 = l.v29;
            let _ = ({ let _ = (l.v152 as i64); ((((l.v29.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add((l.v28.wrapping_add(16_i64)))) });
            return Some(if ((l.v152 as i64) != -1_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_b4eaa0(&[l.v121, 0_i64, 9_i64, (l.v152 as i64)]);
            return Some(64);
        }
        64 => {
            let _ = sub_162a2e2(&[l.v28, l.v30]);
            l.v25 = (l.a2.wrapping_add(344_i64));
            return Some(65);
        }
        65 => {
            return Some(if ((l.v25.wrapping_add(81_i64)) == 0_i64) { 66 } else { 68 });
        }
        66 => {
            return Some(89);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v31 = (l.a2.wrapping_add(432_i64));
            let _ = ((l.a2.wrapping_add(432_i64)), 0_i64);
            l.v32 = (l.a2.wrapping_add(400_i64));
            return Some(69);
        }
        69 => {
            l.v33 = sub_b4d320(&[]);
            let _ = ((l.v3.wrapping_add(400_i64)), l.v33);
            let _ = ((l.v3.wrapping_add(408_i64)), l.v34);
            return Some(if ((l.v33.wrapping_add(((((l.v34.wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))) != 0_i64) { 70 } else { 82 });
        }
        70 => {
            l.v35 = ((l.v3.wrapping_add(400_i64)).wrapping_add((((((l.v3.wrapping_add(408_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64))));
            l.v37 = l.v36;
            let _ = ((l.v3.wrapping_add(416_i64)), l.v35);
            let _ = ((l.v3.wrapping_add(424_i64)), l.v36);
            return Some(71);
        }
        71 => {
            let _ = ({ let _ = l.v141; ({ let _ = l.v35; l.a3 }) });
            l.v38 = l.v141;
            return Some(if (l.v141 == -2_i64) { 72 } else { 76 });
        }
        72 => {
            let _ = (l.v31, 3_i64);
            return Some(73);
        }
        73 => {
            let _ = (l.v134, 3_i64);
            return Some(74);
        }
        74 => {
            l.v65 = l.a1;
            l.v66 = (((((l.v66 as i64) >> 8) << 8) | ((3_i64 as u8) as i64)));
            return Some(104);
        }
        75 => {
            return Some(76);
        }
        76 => {
            l.v50 = (l.v141.wrapping_add(4_i64));
            l.v122 = l.v32;
            l.v51 = l.v31;
            l.v52 = 9_i64;
            return Some(if (l.v141 != -1_i64) { 77 } else { 78 });
        }
        77 => {
            l.v52 = (l.v141.wrapping_add(8_i64));
            return Some(78);
        }
        78 => {
            l.v53 = (l.v3.wrapping_add(416_i64));
            l.v54 = 0_i64;
            return Some(if (l.v141 != -1_i64) { 79 } else { 80 });
        }
        79 => {
            l.v54 = (l.v141.wrapping_add(4_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part2(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_15fc88a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_162a2e2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_3f78c7 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4eaa0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2d27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f46 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd363c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd54ad = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5592 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5624 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd564e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd5665 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd56ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_d2af70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0db0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0e17 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb0e4a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb1f0a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb1f60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb1fa6 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebb6ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            let _ = sub_ebb6ba(&[l.v53]);
            let _ = ((l.v161 as i64), l.v54);
            let _ = (((l.v161 as i64).wrapping_add(1_i64)), l.v52);
            l.v31 = l.v51;
            l.v32 = l.v122;
            let _ = (l.v141, (l.v161 as i64));
            let _ = ((l.v141.wrapping_add(4_i64)), 0_i64);
            let _ = sub_cd549c(&[l.v143, 0_i64, l.v141]);
            l.v39 = (l.v143.wrapping_add(0_i64));
            l.v3 = l.a2;
            let _ = sub_cf5237(&[l.v38, l.v50]);
            return Some(83);
        }
        81 => {
            return Some(82);
        }
        82 => {
            l.v39 = -1_i64;
            return Some(83);
        }
        83 => {
            let _ = sub_162a2e2(&[l.v32, (l.v32.wrapping_add(1_i64))]);
            l.v150 = (_mm_loadu_si128(&[(l.v143.wrapping_add(1_i64))]) as i128);
            let _ = (l.v31, 1_i64);
            return Some(if (l.v39 == -2_i64) { 84 } else { 86 });
        }
        84 => {
            return Some(73);
        }
        85 => {
            return Some(86);
        }
        86 => {
            l.v151 = (_mm_load_si128(&[(l.v150 as i64)]) as i128);
            let _ = sub_cd363c(&[l.v32]);
            return Some(if (l.v39 != -1_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = ((l.v143.wrapping_add(0_i64)), l.v39);
            let _ = ((l.v143.wrapping_add(1_i64)), _mm_load_si128(&[(l.v151 as i64)]));
            let _ = sub_b4eaa0(&[(l.v3.wrapping_add(376_i64)), 0_i64, 13_i64, l.v143]);
            return Some(88);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v55 = (l.v3.wrapping_add(344_i64));
            let _ = sub_cd5624(&[(l.v55.wrapping_add(48_i64))]);
            let _ = sub_eb0db0(&[l.v143, (l.v55.wrapping_add(64_i64)), (l.v55.wrapping_add(72_i64))]);
            let _ = sub_cd564e(&[(l.v55.wrapping_add(48_i64))]);
            l.v56 = (l.v143.wrapping_add(1_i64));
            l.v57 = (l.v143.wrapping_add(2_i64));
            l.v58 = (16_i64.wrapping_mul((l.v143.wrapping_add(2_i64))));
            l.v59 = (l.v143.wrapping_add(1_i64));
            return Some(90);
        }
        90 => {
            return Some(if (l.v58 != 0_i64) { 91 } else { 92 });
        }
        91 => {
            l.v60 = (l.v59.wrapping_add(2_i64));
            let _ = ({ let _ = (l.v59.wrapping_add((((((l.v59.wrapping_add(1_i64)).wrapping_add(16_i64)).wrapping_sub(1_i64)) & -16_i64).wrapping_add(16_i64)))); ({ let _ = (l.v3.wrapping_add(352_i64)); ({ let _ = (l.v3.wrapping_add(360_i64)); ({ let _ = (l.v3.wrapping_add(368_i64)); (l.v3.wrapping_add(376_i64)) }) }) }) });
            l.v58 = (l.v58 as i64).wrapping_sub(16_i64);
            l.v59 = l.v60;
            return Some(90);
        }
        92 => {
            l.v41 = l.v3;
            l.v61 = (l.v3.wrapping_add(376_i64));
            l.v156 = (_mm_loadu_si128(&[(l.v41.wrapping_add(384_i64))]) as i128);
            let _ = sub_eb0e17(&[l.v56, l.v57]);
            let _ = sub_d2af70(&[(l.v143.wrapping_add(0_i64)), l.v56]);
            let _ = ((l.v41.wrapping_add(441_i64)), 1_i64);
            return Some(if (l.v61 == -1_i64) { 93 } else { 95 });
        }
        93 => {
            l.v3 = l.v41;
            return Some(74);
        }
        94 => {
            return Some(95);
        }
        95 => {
            l.v44 = (l.v41.wrapping_add(256_i64));
            let _ = ((l.v41.wrapping_add(256_i64)), l.v61);
            let _ = ((l.v41.wrapping_add(264_i64)), (l.v156 as i64));
            let _ = sub_cd2d27(&[l.v136]);
            let _ = ((l.v41.wrapping_add(281_i64)), 0_i64);
            l.v42 = (l.v41.wrapping_add(240_i64));
            // field: ClientManagerFuture::saved_params ([u8; 240] @ +248)
            l.v43 = (l.v41.wrapping_add(248_i64));
            l.v45 = sub_cd54ad(&[(l.v41.wrapping_add(208_i64))]);
            l.v62 = (l.v41.wrapping_add(184_i64));
            let _ = (l.v136, (l.v41.wrapping_add(168_i64)));
            let _ = ((l.v136.wrapping_add(16_i64)), l.v62);
            let _ = ((l.v41.wrapping_add(312_i64)), l.v42);
            let _ = ((l.v41.wrapping_add(320_i64)), l.v43);
            let _ = ((l.v41.wrapping_add(328_i64)), (l.v41.wrapping_add(256_i64)));
            let _ = ((l.v41.wrapping_add(336_i64)), l.v45);
            let _ = ((l.v41.wrapping_add(344_i64)), l.v46);
            l.v145 = (l.v41.wrapping_add(2032_i64));
            let _ = ((l.v41.wrapping_add(2032_i64)), 0_i64);
            l.v63 = (l.v41.wrapping_add(288_i64));
            return Some(96);
        }
        96 => {
            l.v49 = (l.v41.wrapping_add(352_i64));
            let _ = ((l.v41.wrapping_add(368_i64)), (l.v63.wrapping_add(16_i64)));
            l.v137 = l.v63;
            let _ = ((l.v41.wrapping_add(352_i64)), l.v63);
            let _ = ((l.v41.wrapping_add(376_i64)), l.v42);
            let _ = ((l.v41.wrapping_add(384_i64)), l.v43);
            let _ = ((l.v41.wrapping_add(392_i64)), l.v44);
            let _ = ((l.v41.wrapping_add(400_i64)), l.v45);
            let _ = ((l.v41.wrapping_add(408_i64)), l.v46);
            let _ = ((l.v41.wrapping_add(416_i64)), 4643985272004935680_i64);
            let _ = ((l.v41.wrapping_add(496_i64)), 3_i64);
            l.v144 = (l.v41.wrapping_add(504_i64));
            let _ = ((l.v41.wrapping_add(504_i64)), 0_i64);
            l.v47 = (3_i64 as i32);
            l.v48 = 4643985272004935680_i64;
            return Some(97);
        }
        97 => {
            let _ = ((l.v41.wrapping_add(440_i64)), (l.v49.wrapping_add(16_i64)));
            l.v135 = l.v49;
            let _ = ((l.v41.wrapping_add(424_i64)), l.v49);
            let _ = ((l.v41.wrapping_add(448_i64)), l.v42);
            let _ = ((l.v41.wrapping_add(456_i64)), l.v43);
            let _ = ((l.v41.wrapping_add(464_i64)), l.v44);
            let _ = ((l.v41.wrapping_add(472_i64)), l.v45);
            let _ = ((l.v41.wrapping_add(480_i64)), l.v46);
            let _ = ((l.v41.wrapping_add(500_i64)), (l.v47 as i64));
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.v41.wrapping_add(488_i64)), l.v48);
            l.v64 = l.v41;
            return Some(98);
        }
        98 => {
            return Some(if (2_i64 != 0_i64) { 99 } else { 204 });
        }
        99 => {
            l.v67 = (l.v161 as i64);
            let _ = sub_cd5665(&[(l.v161 as i64), (l.v64.wrapping_add(424_i64))]);
            l.v68 = (l.v64.wrapping_add(448_i64));
            l.v69 = (l.v64.wrapping_add(456_i64));
            l.v70 = (l.v64.wrapping_add(464_i64));
            l.v3 = (l.v64.wrapping_add(472_i64));
            l.v71 = ((l.v64.wrapping_add(480_i64)) as u64);
            let _ = ((l.v64.wrapping_add(512_i64)), (l.v161 as i64));
            let _ = ((l.v64.wrapping_add(528_i64)), l.v162);
            let _ = ((l.v64.wrapping_add(536_i64)), l.v68);
            let _ = ((l.v64.wrapping_add(544_i64)), l.v69);
            let _ = ((l.v64.wrapping_add(552_i64)), l.v70);
            let _ = ((l.v64.wrapping_add(560_i64)), l.v3);
            let _ = ((l.v64.wrapping_add(568_i64)), (l.v71 as i64));
            let _ = ((l.v64.wrapping_add(2024_i64)), 0_i64);
            l.v127 = l.v68;
            l.v123 = l.v69;
            l.v142 = (l.v64.wrapping_add(2024_i64));
            l.v149 = (l.v64.wrapping_add(528_i64));
            l.v132 = (l.v64.wrapping_add(512_i64));
            l.v148 = ((l.v64.wrapping_add(512_i64)) as i128);
            let _ = sub_eb0e4a(&[(l.v64.wrapping_add(576_i64)), (l.v70.wrapping_add(8_i64)), ((l.v70.wrapping_add(8_i64)).wrapping_add((48_i64.wrapping_mul((l.v70.wrapping_add(16_i64))))))]);
            l.v72 = (l.v64.wrapping_add(584_i64));
            l.v73 = (l.v64.wrapping_add(592_i64));
            l.v74 = -1_i64;
            return Some(if (l.v3 != 0_i64) { 100 } else { 111 });
        }
        100 => {
            let _ = sub_3f78c7(&[l.v143, (l.v71 as i64), 0_i64, 1_i64, 1_i64]);
            l.v74 = (l.v143.wrapping_add(1_i64));
            return Some(if ((((l.v143.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 101 } else { 107 });
        }
        101 => {
            let _ = sub_16c973(&[(l.v143.wrapping_add(1_i64)), (l.v143.wrapping_add(2_i64))]);
            return Some(102);
        }
        102 => {
            l.v65 = l.a1;
            let _ = (l.v139, (l.v89 as i64));
            let _ = (l.v142, 3_i64);
            l.v91 = (3_i64 as i8);
            return Some(103);
        }
        103 => {
            let _ = (l.v144, (l.v91 as i64));
            let _ = (l.v145, 3_i64);
            l.v66 = (((((l.v66 as i64) >> 8) << 8) | ((4_i64 as u8) as i64)));
            return Some(104);
        }
        104 => {
            let _ = (l.v147, l.v66);
            return Some(105);
        }
        105 => {
            let _ = (l.v65, -2_i64);
            l.v106 = (3_i64 as i8);
            return Some(208);
        }
        106 => {
            return Some(107);
        }
        107 => {
            l.v67 = (l.v143.wrapping_add(2_i64));
            return Some(if ((l.v71 as i64) != 0_i64) { 108 } else { 109 });
        }
        108 => {
            let _ = memcpy(&[(l.v143.wrapping_add(2_i64)), l.v3, (l.v71 as i64)]);
            return Some(110);
        }
        109 => {
            l.v71 = (0_i64 as u64);
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v3 = l.a2;
            let _ = ((l.a2.wrapping_add(600_i64)), l.v74);
            // field: ClientManagerFuture::opt_token (Option<String> @ +608)
            let _ = ((l.a2.wrapping_add(608_i64)), l.v67);
            let _ = ((l.a2.wrapping_add(616_i64)), (l.v71 as i64));
            let _ = ((l.a2.wrapping_add(624_i64)), (l.v148 as i64));
            let _ = ((l.a2.wrapping_add(640_i64)), l.v149);
            l.v75 = l.v127;
            let _ = ((l.a2.wrapping_add(648_i64)), l.v127);
            // field: ClientManagerFuture::path_str (String @ +656)
            let _ = ((l.a2.wrapping_add(656_i64)), l.v123);
            let _ = ((l.a2.wrapping_add(664_i64)), l.v72);
            let _ = ((l.a2.wrapping_add(672_i64)), l.v73);
            l.v139 = (l.a2.wrapping_add(704_i64));
            let _ = ((l.a2.wrapping_add(704_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(680_i64)), (l.a2.wrapping_add(624_i64)));
            let _ = ((l.a2.wrapping_add(696_i64)), (l.a2.wrapping_add(640_i64)));
            let _ = ((l.a2.wrapping_add(705_i64)), 257_i64);
            let _ = ((l.a2.wrapping_add(712_i64)), (l.a2.wrapping_add(600_i64)));
            // field: ClientManagerFuture::conuid_opt (Option<String> @ +728)
            let _ = ((l.a2.wrapping_add(728_i64)), (l.a2.wrapping_add(616_i64)));
            return Some(if (sub_cd5592(&[(l.a2.wrapping_add(680_i64)), 0_i64]) == 0_i64) { 112 } else { 117 });
        }
        112 => {
            let _ = ((l.a2.wrapping_add(706_i64)), 0_i64);
            l.v155 = (l.a2.wrapping_add(640_i64));
            l.v154 = ((l.a2.wrapping_add(624_i64)) as i128);
            let _ = ((l.a2.wrapping_add(705_i64)), 0_i64);
            l.v153 = (l.a2.wrapping_add(616_i64));
            l.v128 = (l.a2.wrapping_add(600_i64));
            l.v152 = ((l.a2.wrapping_add(600_i64)) as i128);
            l.v77 = ((l.v152 as i64) as i128);
            let _ = ((l.a2.wrapping_add(744_i64)), ((l.v154 as i64).wrapping_add(1_i64)));
            let _ = ((l.a2.wrapping_add(752_i64)), l.v155);
            let _ = ((l.a2.wrapping_add(712_i64)), (l.v77 as i64));
            // field: ClientManagerFuture::conuid_opt (Option<String> @ +728)
            let _ = ((l.a2.wrapping_add(728_i64)), l.v153);
            let _ = ((l.a2.wrapping_add(736_i64)), (l.v154 as i64));
            let _ = ((l.a2.wrapping_add(760_i64)), l.v75);
            let _ = ((l.a2.wrapping_add(768_i64)), l.v123);
            let _ = ((l.a2.wrapping_add(776_i64)), l.v72);
            let _ = ((l.a2.wrapping_add(784_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(1920_i64)), 0_i64);
            let _ = sub_cd56ba(&[l.v143, (l.a2.wrapping_add(712_i64)), l.a3]);
            l.v78 = (l.v143.wrapping_add(0_i64));
            l.v79 = l.a2;
            return Some(if ((l.v143.wrapping_add(0_i64)) != -2_i64) { 113 } else { 115 });
        }
        113 => {
            l.v80 = (l.v143.wrapping_add(1_i64));
            l.v81 = (l.v143.wrapping_add(2_i64));
            l.v124 = (l.v143.wrapping_add(3_i64));
            l.v82 = (l.v143.wrapping_add(4_i64));
            l.v150 = ((l.v143.wrapping_add(5_i64)) as i128);
            let _ = sub_cd2f46(&[(l.a2.wrapping_add(712_i64))]);
            let _ = ((l.a2.wrapping_add(705_i64)), 0_i64);
            return Some(161);
        }
        114 => {
            return Some(115);
        }
        115 => {
            l.v89 = (4_i64 as i8);
            return Some(102);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = ((l.a2.wrapping_add(768_i64)), l.v127);
            let _ = ((l.a2.wrapping_add(776_i64)), l.v123);
            let _ = ((l.a2.wrapping_add(784_i64)), l.v72);
            let _ = ((l.a2.wrapping_add(792_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(800_i64)), 1_i64);
            l.v140 = (l.a2.wrapping_add(802_i64));
            let _ = ((l.a2.wrapping_add(802_i64)), 0_i64);
            l.v146 = (l.a2.wrapping_add(736_i64));
            let _ = ((l.a2.wrapping_add(736_i64)), l.v127);
            let _ = ((l.a2.wrapping_add(744_i64)), l.v123);
            let _ = ((l.a2.wrapping_add(752_i64)), l.v72);
            let _ = ((l.a2.wrapping_add(760_i64)), l.v73);
            let _ = ((l.a2.wrapping_add(801_i64)), 1_i64);
            let _ = sub_eb1f0a(&[]);
            let _ = sub_eb1f60(&[l.v143]);
            return Some(if ((((l.v143.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 118 } else { 119 });
        }
        118 => {
            let _ = sub_15fc88a(&[(l.v143.wrapping_add(1_i64)), (((l.v143.wrapping_add(2_i64)) as u32) as i64)]);
            l.v76 = 0_i64;
            return Some(120);
        }
        119 => {
            l.v83 = (l.v143.wrapping_add(1_i64));
            l.v84 = ((l.v143.wrapping_add(2_i64)) as u32);
            l.v76 = sub_eb1fa6(&[((l.v143.wrapping_add(1_i64)).wrapping_add(8_i64)), (l.a2.wrapping_add(736_i64)), (l.a2.wrapping_add(744_i64))]);
            let _ = sub_15fc88a(&[l.v83, (l.v84 as i64)]);
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part3(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b68180 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f46 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd56ba = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd60e9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb20f5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(if (l.v76 == 0_i64) { 121 } else { 123 });
        }
        121 => {
            return Some(141);
        }
        122 => {
            return Some(123);
        }
        123 => {
            let _ = ((l.a2.wrapping_add(808_i64)), l.v76);
            let _ = sub_eb20f5(&[l.v143, l.v76, l.a3]);
            return Some(if ((l.v143.wrapping_add(0_i64)) == -3_i64) { 124 } else { 127 });
        }
        124 => {
            l.v90 = (3_i64 as i8);
            return Some(125);
        }
        125 => {
            let _ = (l.v140, (l.v90 as i64));
            l.v89 = (3_i64 as i8);
            return Some(102);
        }
        126 => {
            return Some(127);
        }
        127 => {
            let _ = qmemcpy(&[l.v141, l.v143, 0_i64]);
            l.v85 = (l.a2.wrapping_add(808_i64));
            return Some(if (_InterlockedCompareExchange64(&[l.v85, 132_i64, 204_i64]) != 204_i64) { 128 } else { 129 });
        }
        128 => {
            // (*(void (**)(void))(*(_QWORD *)(v85 + 16) + 32LL))();
            return Some(129);
        }
        129 => {
            l.v78 = l.v141;
            return Some(if (l.v141 < -2_i64) { 130 } else { 132 });
        }
        130 => {
            l.v128 = (l.a2.wrapping_add(600_i64));
            l.v80 = (l.v141.wrapping_add(4_i64));
            l.v124 = (l.v141.wrapping_add(12_i64));
            l.v81 = (l.v141.wrapping_add(8_i64));
            l.v82 = (l.v141.wrapping_add(16_i64));
            l.v151 = ((l.v141.wrapping_add(20_i64)) as i128);
            let _ = sub_b68180(&[0_i64, 12_i64]);
            let _ = (l.v140, 1_i64);
            return Some(160);
        }
        131 => {
            return Some(132);
        }
        132 => {
            return Some(if (l.v141 == -2_i64) { 133 } else { 134 });
        }
        133 => {
            let _ = sub_cd60e9(&[l.v141]);
            return Some(134);
        }
        134 => {
            l.v86 = ((l.a2.wrapping_add(801_i64)) as i8);
            l.v87 = ((if ((l.v86 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v88 = (((l.v86 as i64).wrapping_sub(1_i64)) as i8);
            return Some(if ((l.v87 as i64) != 0_i64) { 135 } else { 136 });
        }
        135 => {
            l.v88 = (0_i64 as i8);
            return Some(136);
        }
        136 => {
            let _ = ((l.a2.wrapping_add(801_i64)), (l.v88 as i64));
            return Some(137);
        }
        137 => {
            return Some(if true { 138 } else { 155 });
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(if true { 140 } else { 151 });
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v92 = ((l.a2.wrapping_add(736_i64)) as i128);
            l.v93 = ((l.a2.wrapping_add(752_i64)) as i128);
            let _ = ((l.a2.wrapping_add(808_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(832_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(848_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(856_i64)), (l.v92 as i64));
            let _ = ((l.a2.wrapping_add(872_i64)), (l.v93 as i64));
            let _ = ((l.a2.wrapping_add(2016_i64)), 0_i64);
            let _ = sub_cd56ba(&[l.v143, (l.a2.wrapping_add(808_i64)), l.a3]);
            return Some(if ((l.v143.wrapping_add(0_i64)) == -2_i64) { 142 } else { 144 });
        }
        142 => {
            l.v90 = (4_i64 as i8);
            return Some(125);
        }
        143 => {
            return Some(144);
        }
        144 => {
            let _ = qmemcpy(&[l.v141, l.v143, 0_i64]);
            let _ = sub_cd2f46(&[(l.a2.wrapping_add(808_i64))]);
            l.v94 = ((l.a2.wrapping_add(801_i64)) as u8);
            l.v78 = l.v141;
            return Some(if ((l.v94 as i64) < 2_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(156);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(if (l.v141 != -1_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(151);
        }
        149 => {
            return Some(150);
        }
        150 => {
            let _ = ((l.a2.wrapping_add(801_i64)), ((l.v94 as i64).wrapping_sub(1_i64)));
            let _ = sub_3f795d(&[(l.v141.wrapping_add(4_i64)), (l.v141.wrapping_add(8_i64))]);
            return Some(139);
        }
        151 => {
            return Some(if (((l.v141.wrapping_add(24_i64)).wrapping_sub(200_i64)) < 100_i64) { 152 } else { 154 });
        }
        152 => {
            return Some(155);
        }
        153 => {
            return Some(154);
        }
        154 => {
            let _ = ((l.a2.wrapping_add(801_i64)), ((l.v94 as i64).wrapping_sub(1_i64)));
            let _ = sub_cd2e37(&[l.v141]);
            return Some(137);
        }
        155 => {
            return Some(156);
        }
        156 => {
            l.v80 = (l.v141.wrapping_add(4_i64));
            l.v95 = (l.v141.wrapping_add(12_i64));
            l.v81 = (l.v141.wrapping_add(8_i64));
            l.v82 = (l.v141.wrapping_add(16_i64));
            l.v151 = ((l.v141.wrapping_add(20_i64)) as i128);
            let _ = (l.v140, 1_i64);
            return Some(if (l.v78 == -2_i64) { 157 } else { 159 });
        }
        157 => {
            l.v89 = (3_i64 as i8);
            l.v3 = l.a2;
            return Some(102);
        }
        158 => {
            return Some(159);
        }
        159 => {
            l.v124 = l.v95;
            l.v128 = (l.a2.wrapping_add(600_i64));
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part4(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let DWORD2 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __PAIR128__ = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d1480 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19d2a80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1fa1ea0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_4de676 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2df1 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e54 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e98 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f07 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2f12 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v150 = ((l.v151 as i64) as i128);
            let _ = sub_cd2f12(&[l.v146]);
            l.v79 = l.a2;
            let _ = sub_cd2f07(&[(l.a2.wrapping_add(712_i64)), (l.a2.wrapping_add(720_i64))]);
            let _ = ((l.a2.wrapping_add(705_i64)), 0_i64);
            let _ = sub_cd2c2a(&[(l.a2.wrapping_add(680_i64))]);
            return Some(161);
        }
        161 => {
            let _ = ((l.v79.wrapping_add(706_i64)), 0_i64);
            let _ = ((l.v79.wrapping_add(704_i64)), 1_i64);
            let _ = sub_cd2e98(&[l.v128]);
            l.v96 = 0_i64;
            return Some(if (l.v78 == -1_i64) { 162 } else { 163 });
        }
        162 => {
            l.v82 = l.v124;
            return Some(164);
        }
        163 => {
            l.v160 = ((l.v150 as i64) as i128);
            l.v96 = l.v80;
            l.v80 = l.v81;
            l.v81 = l.v124;
            return Some(164);
        }
        164 => {
            l.v97 = l.a2;
            let _ = sub_4de676(&[(l.a2.wrapping_add(576_i64)), (l.a2.wrapping_add(584_i64))]);
            l.v157 = ((l.v160 as i64) as i128);
            let _ = ((l.a2.wrapping_add(2024_i64)), 1_i64);
            l.v158 = ((l.v157 as i64) as i128);
            let _ = sub_cd2df1(&[l.v132]);
            return Some(if (l.v78 == -1_i64) { 165 } else { 166 });
        }
        165 => {
            l.v125 = l.v82;
            return Some(202);
        }
        166 => {
            let _ = (l.v143, (l.v158 as i64));
            let _ = ((l.a2.wrapping_add(512_i64)), l.v78);
            let _ = ((l.a2.wrapping_add(520_i64)), l.v96);
            let _ = ((l.a2.wrapping_add(528_i64)), l.v80);
            let _ = ((l.a2.wrapping_add(536_i64)), l.v81);
            let _ = ((l.a2.wrapping_add(544_i64)), l.v82);
            let _ = ((l.a2.wrapping_add(552_i64)), l.v143);
            return Some(if ((l.a2.wrapping_add(500_i64)) != 0_i64) { 167 } else { 200 });
        }
        167 => {
            l.v99 = 0_i64;
            l.v100 = 0_i64;
            return Some(168);
        }
        168 => {
            return Some(if (l.v99 == 14_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(201);
        }
        170 => {
            return Some(171);
        }
        171 => {
            l.v101 = ((if ((0_i64.wrapping_add(l.v99)) == (l.a2.wrapping_add(560_i64))) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v99 = (l.v99 as i64).wrapping_add(2_i64);
            return Some(if (!((l.v101 as i64) != 0_i64)) { 168 } else { 172 });
        }
        172 => {
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            l.v102 = ((l.a2.wrapping_add(488_i64)) as f64);
            let _ = ((l.a2.wrapping_add(568_i64)), (l.v102 as i64));
            let _ = ((l.a2.wrapping_add(680_i64)), 0_i64);
            return Some(if ((l.v102 as i64) <= ((0.0_f64).to_bits() as i64)) { 173 } else { 176 });
        }
        173 => {
            return Some(174);
        }
        174 => {
            l.v64 = l.a2;
            let _ = ((l.a2.wrapping_add(680_i64)), 1_i64);
            let _ = sub_cd2e27(&[(l.a2.wrapping_add(568_i64)), l.v98, l.v100, l.v99]);
            let _ = (((l.a2.wrapping_add(500_i64)).wrapping_neg()).wrapping_neg());
            // field: ClientManagerFuture::active_params ([u8; 240] @ +488)
            let _ = ((l.a2.wrapping_add(488_i64)), ((l.a2.wrapping_add(488_i64)).wrapping_add((l.a2.wrapping_add(488_i64)))));
            let _ = sub_cd2e37(&[(l.a2.wrapping_add(512_i64))]);
            return Some(98);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.v103 = (({ let _d = ((1000.0_f64).to_bits() as i64); if _d == 0 { 0_i64 } else { (l.v102 as i64).wrapping_div(_d) } }) as f64);
            l.v104 = 0_i64;
            return Some(if (((l.v103 as i64).wrapping_shr((57_i64 as u32))) >= 31_i64) { 177 } else { 194 });
        }
        177 => {
            l.v109 = ((((l.v103 as i64) & 4503599627370495_i64).wrapping_add(4503599627370496_i64)) as u64);
            l.v110 = ((l.v103 as i64).wrapping_shr((52_i64 as u32)));
            return Some(if (((l.v103 as i64).wrapping_shr((52_i64 as u32))) >= 1023_i64) { 178 } else { 188 });
        }
        178 => {
            return Some(if (l.v110 >= 1075_i64) { 179 } else { 182 });
        }
        179 => {
            return Some(if (l.v110 >= 1087_i64) { 180 } else { 181 });
        }
        180 => {
            l.v152 = ((((((l.v152 as i64) >> 8) << 8) | ((1_i64 as u8) as i64))) as i128);
            let _ = (l.v141, (l.v152 as i64));
            let _ = ((l.v141.wrapping_add(4_i64)), 0_i64);
            let _ = sub_1724b0(&[0_i64, l.v141, 0_i64]);
            return Some(181);
        }
        181 => {
            l.v105 = (((l.v109 as i64).wrapping_shl(((l.v110.wrapping_sub(51_i64)) as u32))) as u64);
            return Some(187);
        }
        182 => {
            l.v115 = (((l.v109 as i64).wrapping_shr(((51_i64.wrapping_sub(l.v110)) as u32))) as u64);
            l.v117 = ((1000000000_i64.wrapping_mul((((l.v103 as i64).wrapping_shl(((l.v110.wrapping_add(1_i64)) as u32))) & 4503599627370495_i64))) as i128);
            l.v116 = ((l.v117 as i64).wrapping_shr((52_i64 as u32)));
            let _ = (DWORD2(&[(l.v117 as i64)]), 0_i64);
            return Some(if (((l.v117 as i64) & 2251799813685248_i64) != 0_i64) { 183 } else { 184 });
        }
        183 => {
            let _ = (DWORD2(&[(l.v117 as i64)]), ((l.v116 & 1_i64) | (if (((l.v117 as i64) & 4503599627369984_i64) != 2251799813685248_i64) { 1_i64 } else { 0_i64 })));
            return Some(184);
        }
        184 => {
            l.v104 = (l.v116.wrapping_add(DWORD2(&[(l.v117 as i64)])));
            let _ = (0_i64, (if (l.v104 == 1000000000_i64) { 1_i64 } else { 0_i64 }));
            return Some(if (l.v104 == 1000000000_i64) { 185 } else { 186 });
        }
        185 => {
            l.v104 = 0_i64;
            return Some(186);
        }
        186 => {
            l.v105 = ((0_i64.wrapping_add((l.v115 as i64))) as u64);
            return Some(187);
        }
        187 => {
            return Some(193);
        }
        188 => {
            l.v111 = sub_1fa1ea0(&[(((l.v103 as i64) & 4503599627370495_i64).wrapping_add(4503599627370496_i64)), 0_i64, (l.v110.wrapping_add(45_i64))]);
            l.v113 = ((__PAIR128__(&[(l.v112 as i64), l.v111]).wrapping_mul(1000000000_i64)).wrapping_shr((64_i64 as u32)));
            l.v114 = (0_i64 as i32);
            return Some(if (l.v113 < 0_i64) { 189 } else { 190 });
        }
        189 => {
            l.v114 = (((((((l.v113 as u64) >> 32) as u8) as i64) & 1_i64) | (if (((1000000000_i64.wrapping_mul(l.v111)) | (l.v113 ^ 2147483648_i64)) != 0_i64) { 1_i64 } else { 0_i64 })) as i32);
            return Some(190);
        }
        190 => {
            l.v104 = ((((l.v113 as u64) >> 32) as i64).wrapping_add((l.v114 as i64)));
            l.v105 = ((if (l.v104 == 1000000000_i64) { 1_i64 } else { 0_i64 }) as u64);
            return Some(if (l.v104 == 1000000000_i64) { 191 } else { 192 });
        }
        191 => {
            l.v104 = 0_i64;
            return Some(192);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(195);
        }
        194 => {
            l.v105 = (0_i64 as u64);
            return Some(195);
        }
        195 => {
            let _ = sub_19d2a80(&[l.v143, (l.v105 as i64), l.v104, 0_i64]);
            let _ = qmemcpy(&[(l.a2.wrapping_add(576_i64)), l.v143, 104_i64]);
            return Some(if (sub_19d1480(&[(l.a2.wrapping_add(576_i64))]) == 0_i64) { 196 } else { 198 });
        }
        196 => {
            let _ = sub_cd2e54(&[(l.a2.wrapping_add(576_i64))]);
            return Some(174);
        }
        197 => {
            return Some(198);
        }
        198 => {
            let _ = ((l.a2.wrapping_add(680_i64)), 3_i64);
            l.v91 = (4_i64 as i8);
            l.v3 = l.a2;
            l.v65 = l.a1;
            return Some(103);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/6 | addr=0xcd3bfe | source=crates/kr-net/src/http.rs:236 | blocks=200..210
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_cd3bfe_part5(l: &mut LocalsCD3BFE, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c2a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c7a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2d5c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2d7a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2da3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cf5237 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v125 = l.v82;
            l.v97 = l.a2;
            l.v159 = ((l.a2.wrapping_add(552_i64)) as i128);
            return Some(202);
        }
        202 => {
            return Some(204);
        }
        203 => {
            return Some(98);
        }
        204 => {
            let _ = sub_cd2c2a(&[(l.v97.wrapping_add(424_i64))]);
            let _ = (l.a1, l.v78);
            let _ = ((l.a1.wrapping_add(1_i64)), l.v96);
            let _ = ((l.a1.wrapping_add(2_i64)), l.v80);
            let _ = ((l.a1.wrapping_add(3_i64)), l.v81);
            let _ = ((l.a1.wrapping_add(4_i64)), l.v125);
            let _ = ((l.a1.wrapping_add(5_i64)), (l.v159 as i64));
            l.v106 = (1_i64 as i8);
            let _ = ((l.v97.wrapping_add(504_i64)), 1_i64);
            let _ = sub_cd2da3(&[l.v135]);
            let _ = ((l.v97.wrapping_add(2032_i64)), 1_i64);
            let _ = sub_cd2d5c(&[l.v137]);
            let _ = sub_cd2d7a(&[(l.v97.wrapping_add(256_i64))]);
            let _ = sub_3f795d(&[(l.v97.wrapping_add(232_i64)), (l.v97.wrapping_add(240_i64))]);
            let _ = sub_cf5237(&[(l.v97.wrapping_add(208_i64)), (l.v97.wrapping_add(216_i64))]);
            l.v65 = l.a1;
            let _ = ((l.v97.wrapping_add(281_i64)), 0_i64);
            l.v66 = l.a1;
            let _ = ((l.v97.wrapping_add(280_i64)), 1_i64);
            l.v3 = l.v97;
            return Some(if (l.v66 == -2_i64) { 205 } else { 207 });
        }
        205 => {
            return Some(105);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.v66 = (((((l.v66 as i64) >> 8) << 8) | ((sub_cd2c7a(&[l.v129, l.v108, l.v107, l.a1]) as u8) as i64)));
            return Some(208);
        }
        208 => {
            let _ = ((l.v3.wrapping_add(2040_i64)), (l.v106 as i64));
            l._ret = (l.v66 as i8);
            return None;
        }
        209 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0xcd3bfe | size=6139B | source=crates/kr-net/src/http.rs:236
// attributed_module=kr_net::util | attr_crate=kr-net | attr_source=crates/kr-net/src/util.rs:4 | confidence=medium (uncertain)
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cd3bfe(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = LocalsCD3BFE {
        a1,
        a2,
        a3,
        v10: 0_i64,
        v100: 0_i64,
        v101: false,
        v102: 0.0_f64,
        v103: 0.0_f64,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i8,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_i32,
        v115: 0_u64,
        v116: 0_i64,
        v117: 0_i128,
        v12: false,
        v121: 0_i64,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i8,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v134: 0_i64,
        v135: 0_i64,
        v136: 0_i64,
        v137: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v143: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i128,
        v149: 0_i64,
        v15: 0_i128,
        v150: 0_i128,
        v151: 0_i128,
        v152: 0_i128,
        v153: 0_i64,
        v154: 0_i128,
        v155: 0_i64,
        v156: 0_i128,
        v157: 0_i128,
        v158: 0_i128,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i128,
        v161: 0_i128,
        v162: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i8,
        v27: 0_i8,
        v28: 0_i64,
        v29: 0_i64,
        v3: 0_i64,
        v30: 0_i64,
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
        v40: 0_i32,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i32,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_u64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i64,
        v74: 0_i64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i128,
        v78: 0_i64,
        v79: 0_i64,
        v8: 0_u64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_u32,
        v85: 0_i64,
        v86: 0_i8,
        v87: false,
        v88: 0_i8,
        v89: 0_i8,
        v9: 0_i64,
        v90: 0_i8,
        v91: 0_i8,
        v92: 0_i128,
        v93: 0_i128,
        v94: 0_u8,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_cd3bfe_part0(&mut l, _pc),
            1 => sub_cd3bfe_part1(&mut l, _pc),
            2 => sub_cd3bfe_part2(&mut l, _pc),
            3 => sub_cd3bfe_part3(&mut l, _pc),
            4 => sub_cd3bfe_part4(&mut l, _pc),
            5 => sub_cd3bfe_part5(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

#[cold]
#[inline(never)]
fn panic_http_resumed_1728f0(_loc: usize) -> ! {
    panic!("async fn resumed after completion (crates/kr-net/src/http.rs:247)");
}

// External callee sub_CD2C41 (inner future drop) is not in bodies.tar.gz.
unsafe fn drop_inner_cd2c41(_ptr: *mut u8) {}

// External callee sub_EA9A89 (inner future drop) is not in bodies.tar.gz.
unsafe fn drop_inner_ea9a89(_ptr: *mut u8) {}

// evidence=ida-playable | addr=0xcdd740 | size=136B | source=crates/kr-net/src/http.rs:247
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:247 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_cdd740(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    use self::drop_inner_cd2c41 as sub_cd2c41;
    use self::panic_http_resumed_1728f0 as sub_1728f0;
    unsafe {
        let base = a2 as *mut u8;
        if *base.add(2072) != 0 {
            if *base.add(2072) != 3 {
                sub_1728f0(0);
            }
        } else {
            let v5 = (base.add(16) as *const i64).read_unaligned();
            (base.add(24) as *mut i64).write_unaligned(-1);
            (base.add(48) as *mut u128).write_unaligned(0);
            (base.add(64) as *mut i64).write_unaligned(0x0101_0101_0101_0101_i64);
            let head = (base as *const u128).read_unaligned();
            (base.add(72) as *mut u128).write_unaligned(head);
            (base.add(88) as *mut i64).write_unaligned(v5);
            *base.add(2064) = 0;
        }
        sub_cd3bfe(a1, a2.wrapping_add(24), a3);
        let mut result: i8 = 3;
        if (a1 as *const i64).read_unaligned() != -2 {
            sub_cd2c41(base.add(24));
            result = 1;
        }
        *base.add(2072) = result as u8;
        result
    }
}

// evidence=ida-playable | addr=0xec805d | size=136B | source=crates/kr-net/src/http.rs:247
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:247 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unused_parens, dead_code)]
pub fn sub_ec805d(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    use self::drop_inner_ea9a89 as sub_ea9a89;
    use self::panic_http_resumed_1728f0 as sub_1728f0;
    unsafe {
        let base = a2 as *mut u8;
        if *base.add(2072) != 0 {
            if *base.add(2072) != 3 {
                sub_1728f0(0);
            }
        } else {
            let v5 = (base.add(16) as *const i64).read_unaligned();
            (base.add(24) as *mut i64).write_unaligned(-1);
            (base.add(48) as *mut u128).write_unaligned(0);
            (base.add(64) as *mut i64).write_unaligned(0x0101_0101_0101_0101_i64);
            let head = (base as *const u128).read_unaligned();
            (base.add(72) as *mut u128).write_unaligned(head);
            (base.add(88) as *mut i64).write_unaligned(v5);
            *base.add(2064) = 0;
        }
        sub_eab86d(a1, a2.wrapping_add(24), a3);
        let mut result: i8 = 3;
        if (a1 as *const i64).read_unaligned() != -2 {
            sub_ea9a89(base.add(24));
            result = 1;
        }
        *base.add(2072) = result as u8;
        result
    }
}

#[cfg(test)]
mod lifted_net_http_poll_tests {
    use super::{sub_cdd740, sub_ec805d};

    #[test]
    fn test_cdd740_init_and_complete_state() {
        let mut state = vec![0u8; 2080];
        state[0..8].copy_from_slice(&0x1122334455667788u64.to_le_bytes());
        state[8..16].copy_from_slice(&0x99aabbccddeeff00u64.to_le_bytes());
        state[16..24].copy_from_slice(&0x0102030405060708u64.to_le_bytes());
        state[2064] = 9;
        state[2072] = 0;

        let mut out: i64 = -2;
        let rc = sub_cdd740((&mut out as *mut i64) as i64, state.as_mut_ptr() as i64, 0);
        assert_eq!(rc, 3);
        assert_eq!(state[2072], 3);
        assert_eq!(i64::from_le_bytes(state[24..32].try_into().unwrap()), -1);
        assert_eq!(i64::from_le_bytes(state[64..72].try_into().unwrap()), 0x0101_0101_0101_0101_i64);
        assert_eq!(&state[72..96], &state[0..24]);
        assert_eq!(state[2064], 0);

        out = 0;
        let rc2 = sub_cdd740((&mut out as *mut i64) as i64, state.as_mut_ptr() as i64, 0);
        assert_eq!(rc2, 1);
        assert_eq!(state[2072], 1);
    }

    #[test]
    fn test_cdd740_panics_when_resumed_after_done() {
        let mut state = vec![0u8; 2080];
        state[2072] = 1;
        let mut out: i64 = 0;
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sub_cdd740((&mut out as *mut i64) as i64, state.as_mut_ptr() as i64, 0);
        }));
        assert!(res.is_err());
    }

    #[test]
    fn test_ec805d_init_and_complete_state() {
        let mut state = vec![0u8; 2080];
        state[0..8].copy_from_slice(&0xaabbccddeeff0011u64.to_le_bytes());
        state[8..16].copy_from_slice(&0x2233445566778899u64.to_le_bytes());
        state[16..24].copy_from_slice(&0xdeadbeefcafebabeu64.to_le_bytes());
        state[2064] = 7;
        state[2072] = 0;

        let mut out: i64 = -2;
        let rc = sub_ec805d((&mut out as *mut i64) as i64, state.as_mut_ptr() as i64, 0);
        assert_eq!(rc, 3);
        assert_eq!(state[2072], 3);
        assert_eq!(&state[72..96], &state[0..24]);
        assert_eq!(state[2064], 0);

        out = 0;
        let rc2 = sub_ec805d((&mut out as *mut i64) as i64, state.as_mut_ptr() as i64, 0);
        assert_eq!(rc2, 1);
        assert_eq!(state[2072], 1);
    }
}

// split-locals | addr=0x897c80 | source=crates/kr-net/src/http.rs:256 | blocks=74 | chunks=2
#[allow(dead_code)]
struct Locals897C80 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i128,
    ptr: i64,
    result: i8,
    v10: i64,
    v12: i64,
    v13: i64,
    v14: i64,
    v15: i64,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: i8,
    v20: i64,
    v21: i8,
    v22: i64,
    v24: i64,
    v25: i64,
    v26: i128,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i128,
    v33: i64,
    v34: i64,
    v35: i128,
    v36: i64,
    v6: i64,
    v7: i128,
    v8: i128,
    v9: i64,
    _ret: i8,
}

// split-helper 1/2 | addr=0x897c80 | source=crates/kr-net/src/http.rs:256 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_897c80_part0(l: &mut Locals897C80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_7115e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_711b70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9a95 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            return Some(if ((l.a2.wrapping_add(2152_i64)) != 0_i64) { 1 } else { 4 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(2152_i64)) != 3_i64) { 2 } else { 3 });
        }
        2 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(3);
        }
        3 => {
            return Some(5);
        }
        4 => {
            let _ = ((l.v24.wrapping_add(3_i64)), (l.a2.wrapping_add(40_i64)));
            let _ = ((l.v24.wrapping_add(1_i64)), (l.a2.wrapping_add(24_i64)));
            l.v6 = (l.a2.wrapping_add(64_i64));
            let _ = ((l.v24.wrapping_add(0_i64)), (l.a2.wrapping_add(16_i64)));
            let _ = (l.ptr, l.a2);
            let _ = ((l.a2.wrapping_add(88_i64)), (l.a2.wrapping_add(72_i64)));
            l.v7 = (l.ptr as i128);
            l.v8 = (l.v24 as i128);
            let _ = qmemcpy(&[(l.v34.wrapping_add(2_i64)), l.v24, 32_i64]);
            let _ = (l.v34, l.ptr);
            let _ = ((l.a2.wrapping_add(136_i64)), (l.v24.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(120_i64)), (l.v8 as i64));
            let _ = ((l.a2.wrapping_add(104_i64)), (l.v7 as i64));
            l.a4 = ((l.a2.wrapping_add(48_i64)) as i128);
            let _ = ((l.a2.wrapping_add(152_i64)), (l.a4 as i64));
            let _ = ((l.a2.wrapping_add(168_i64)), l.v6);
            let _ = ((l.a2.wrapping_add(2144_i64)), 0_i64);
            return Some(5);
        }
        5 => {
            l.v9 = (l.a2.wrapping_add(104_i64));
            let _ = sub_711b70(&[l.ptr, (l.a2.wrapping_add(104_i64)), (l.a4 as i64), l.a3]);
            l.v10 = (l.ptr.wrapping_add(0_i64));
            return Some(if ((l.ptr.wrapping_add(0_i64)) != -2_i64) { 6 } else { 71 });
        }
        6 => {
            l.v12 = (l.ptr.wrapping_add(1_i64));
            let _ = qmemcpy(&[l.v28, l.v24, 24_i64]);
            l.v35 = ((l.v24.wrapping_add(3_i64)) as i128);
            return Some(if ((l.a2.wrapping_add(2144_i64)) == 3_i64) { 7 } else { 11 });
        }
        7 => {
            let _ = sub_7115e0(&[(l.a2.wrapping_add(176_i64))]);
            return Some(if (l.v10 != -1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(19);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(68);
        }
        11 => {
            return Some(if ((l.a2.wrapping_add(2144_i64)) == 0_i64) { 12 } else { 17 });
        }
        12 => {
            return Some(if (((l.a2.wrapping_add(128_i64)) >= 11_i64) && ((l.a2.wrapping_add(144_i64)) != 0_i64)) { 13 } else { 14 });
        }
        13 => {
            let _ = free(&[(l.a2.wrapping_add(136_i64))]);
            return Some(14);
        }
        14 => {
            return Some(if (l.v9 > 0_i64) { 15 } else { 16 });
        }
        15 => {
            let _ = free(&[(l.a2.wrapping_add(112_i64))]);
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (l.v10 != -1_i64) { 18 } else { 67 });
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v32 = ((l.v35 as i64) as i128);
            let _ = qmemcpy(&[l.v31, l.v28, 0_i64]);
            let _ = ((l.v30.wrapping_add(0_i64)), l.v10);
            let _ = ((l.v30.wrapping_add(1_i64)), l.v12);
            let _ = sub_b4fda0(&[l.ptr, l.v30, (l.a2.wrapping_add(88_i64)), (l.a2.wrapping_add(96_i64))]);
            l.v13 = (l.ptr.wrapping_add(1_i64));
            let _ = qmemcpy(&[l.v29, l.v24, 24_i64]);
            return Some(if ((((l.ptr.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 20 } else { 35 });
        }
        20 => {
            let _ = qmemcpy(&[l.v25, l.v29, 0_i64]);
            return Some(if (l.v10 != 0_i64) { 21 } else { 22 });
        }
        21 => {
            let _ = free(&[l.v12]);
            return Some(22);
        }
        22 => {
            l.v22 = (l.v31.wrapping_add(2_i64));
            l.v14 = (l.v32 as i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 23 } else { 30 });
        }
        23 => {
            l.v15 = (l.v22.wrapping_add(32_i64));
            return Some(24);
        }
        24 => {
            return Some(if ((l.v15.wrapping_sub(4_i64)) != 0_i64) { 25 } else { 26 });
        }
        25 => {
            let _ = free(&[(l.v15.wrapping_sub(3_i64))]);
            return Some(26);
        }
        26 => {
            return Some(if ((l.v15.wrapping_sub(1_i64)) != 0_i64) { 27 } else { 28 });
        }
        27 => {
            return Some(28);
        }
        28 => {
            l.v15 = (l.v15 as i64).wrapping_add(6_i64);
            l.v14 = (l.v14 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v14 != 0_i64) { 24 } else { 29 });
        }
        29 => {
            return Some(30);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(if ((l.v31.wrapping_add(1_i64)) != 0_i64) { 32 } else { 33 });
        }
        32 => {
            let _ = free(&[l.v22]);
            return Some(33);
        }
        33 => {
            return Some(69);
        }
        34 => {
            return Some(35);
        }
        35 => {
            let _ = ((l.v36.wrapping_add(0_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = qmemcpy(&[(l.v36.wrapping_add(1_i64)), l.v29, 24_i64]);
            let _ = sub_eb9a95(&[l.v33, l.v36]);
            let _ = sub_5946b0(&[l.v36]);
            return Some(if ((l.v33.wrapping_add(0_i64)) == -1_i64) { 36 } else { 52 });
        }
        36 => {
            l.v18 = (l.v33.wrapping_add(1_i64));
            let _ = ((l.v26 as i64), 0_i64);
            let _ = (((l.v26 as i64).wrapping_add(1_i64)), 1_i64);
            l.v27 = 0_i64;
            let _ = ((l.v34.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.v34.wrapping_add(0_i64)), (l.v26 as i64));
            let _ = ((l.v34.wrapping_add(1_i64)), 0_i64);
            return Some(if (((l.v33.wrapping_add(1_i64)).wrapping_add(3_i64)) != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), (l.v33.wrapping_add(1_i64)));
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(0_i64)), ((l.v33.wrapping_add(1_i64)).wrapping_add(24_i64)));
            let _ = ((l.v24.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v24.wrapping_add(2_i64)), ((l.v33.wrapping_add(1_i64)).wrapping_add(32_i64)));
            let _ = ((l.v24.wrapping_add(3_i64)), 0_i64);
            l.v19 = (sub_34ccb0(&[(l.v26 as i64), 0_i64, 0_i64, l.ptr]) as i8);
            return Some(39);
        }
        38 => {
            l.v19 = (sub_1774c90(&[(l.v33.wrapping_add(1_i64)), l.v34]) as i8);
            return Some(39);
        }
        39 => {
            return Some(if ((l.v19 as i64) != 0_i64) { 40 } else { 41 });
        }
        _ => None,
    }
}

// split-helper 2/2 | addr=0x897c80 | source=crates/kr-net/src/http.rs:256 | blocks=40..74
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_897c80_part1(l: &mut Locals897C80, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            let _ = sub_172770(&[0_i64, 55_i64, (l.v21 as i64), 0_i64, 0_i64]);
            return Some(41);
        }
        41 => {
            let _ = ((l.v24.wrapping_add(0_i64)), l.v27);
            let _ = (l.ptr, (l.v26 as i64));
            return Some(if (l.v18 == 1_i64) { 42 } else { 45 });
        }
        42 => {
            l.v20 = ((l.v18.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v20.wrapping_sub(2_i64)) >= 2_i64) && (l.v20 != 0_i64)) { 43 } else { 44 });
        }
        43 => {
            let _ = ((l.v18.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(44);
        }
        44 => {
            return Some(48);
        }
        45 => {
            return Some(if ((l.v18 == 0_i64) && ((l.v18.wrapping_add(2_i64)) != 0_i64)) { 46 } else { 47 });
        }
        46 => {
            let _ = free(&[(l.v18.wrapping_add(1_i64))]);
            return Some(47);
        }
        47 => {
            return Some(48);
        }
        48 => {
            let _ = free(&[l.v18]);
            let _ = ((l.v25.wrapping_add(2_i64)), (l.v24.wrapping_add(0_i64)));
            let _ = (l.v25, l.ptr);
            l.v13 = 2_i64;
            return Some(if (l.v10 == 0_i64) { 49 } else { 51 });
        }
        49 => {
            return Some(57);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(56);
        }
        52 => {
            let _ = qmemcpy(&[l.v25, l.v33, 0_i64]);
            l.v13 = -1_i64;
            return Some(if (l.v10 == 0_i64) { 53 } else { 55 });
        }
        53 => {
            return Some(57);
        }
        54 => {
            return Some(55);
        }
        55 => {
            return Some(56);
        }
        56 => {
            let _ = free(&[l.v12]);
            return Some(57);
        }
        57 => {
            l.v22 = (l.v31.wrapping_add(2_i64));
            l.v16 = (l.v32 as i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 58 } else { 65 });
        }
        58 => {
            l.v17 = (l.v22.wrapping_add(32_i64));
            return Some(59);
        }
        59 => {
            return Some(if ((l.v17.wrapping_sub(4_i64)) != 0_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = free(&[(l.v17.wrapping_sub(3_i64))]);
            return Some(61);
        }
        61 => {
            return Some(if ((l.v17.wrapping_sub(1_i64)) != 0_i64) { 62 } else { 63 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v17 = (l.v17 as i64).wrapping_add(6_i64);
            l.v16 = (l.v16 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v16 != 0_i64) { 59 } else { 64 });
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(31);
        }
        66 => {
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            let _ = qmemcpy(&[l.v25, l.v28, 0_i64]);
            l.v13 = l.v12;
            return Some(69);
        }
        69 => {
            let _ = (l.a1, l.v13);
            let _ = qmemcpy(&[(l.a1.wrapping_add(1_i64)), l.v25, 24_i64]);
            l.result = (1_i64 as i8);
            return Some(72);
        }
        70 => {
            return Some(71);
        }
        71 => {
            let _ = (l.a1, -2_i64);
            l.result = (3_i64 as i8);
            return Some(72);
        }
        72 => {
            let _ = ((l.a2.wrapping_add(2152_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        73 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x897c80 | size=1336B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_897c80(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i128) -> i8 {
    let mut l = Locals897C80 {
        a1,
        a2,
        a3,
        a4,
        ptr: 0_i64,
        result: 0_i8,
        v10: 0_i64,
        v12: 0_i64,
        v13: 0_i64,
        v14: 0_i64,
        v15: 0_i64,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i8,
        v20: 0_i64,
        v21: 0_i8,
        v22: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i128,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i128,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i128,
        v36: 0_i64,
        v6: 0_i64,
        v7: 0_i128,
        v8: 0_i128,
        v9: 0_i64,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_897c80_part0(&mut l, _pc),
            1 => sub_897c80_part1(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0xcd7873 | size=461B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cd7873(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v11: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9a27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v12;
    // __m256i v17;
    // __m256i v20;
    // __m256i v23;
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v16 = (a2.wrapping_add(5_i64));
        v15 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v14 = (a2.wrapping_add(2_i64));
        v13 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        v6 = ((v13 as i64) as i128);
        v7 = v14;
        v8 = (v15 as i64);
        let _ = ((a2.wrapping_add(17_i64)), ((v15 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v16);
        let _ = ((a2.wrapping_add(15_i64)), v7);
        let _ = ((a2.wrapping_add(16_i64)), v8);
        let _ = ((a2.wrapping_add(104_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_cd3bfe(&[v19, (a2.wrapping_add(104_i64)), a3]);
    v9 = v19;
    if (v19 == -2_i64) {
        let _ = (a1, -2_i64);
        result = (3_i64 as i8);
    } else {
        let _ = (0_i64, 0_i64);
        v18 = ((v21 as i64) as i128);
        let _ = sub_cd2c41(&[(a2.wrapping_add(104_i64))]);
        if (v9 == -1_i64) {
            let _ = (0_i64, 0_i64);
        } else {
            v24 = ((v18 as i64) as i128);
            let _ = (0_i64, 0_i64);
            v22 = v9;
            let _ = sub_b4fda0(&[(v25 as i64), v22, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v25 as i64) == 1_i64) {
                let _ = (0_i64, (v26.wrapping_add(0_i64)));
            } else {
                let _ = sub_eb9a27(&[0_i64, v26]);
            }
            let _ = sub_cd2e37(&[v22]);
        }
        v11 = (0_i64 as i128);
        let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
        let _ = (a1, (v11 as i64));
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xcdaf86 | size=490B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cdaf86(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i32 = 0_i32;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb632c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v11 = (a2.wrapping_add(5_i64));
        v10 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v9 = (a2.wrapping_add(2_i64));
        v8 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        let _ = ((a2.wrapping_add(17_i64)), ((v10 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v11);
        let _ = ((a2.wrapping_add(15_i64)), v9);
        let _ = ((a2.wrapping_add(16_i64)), (v10 as i64));
        let _ = ((a2.wrapping_add(104_i64)), (v8 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_cd3bfe(&[v15, (a2.wrapping_add(104_i64)), a3]);
    v6 = v15;
    if (v15 == -2_i64) {
        let _ = (a1, -1_i64);
        result = (3_i64 as i8);
    } else {
        v13 = ((v17 as i64) as i128);
        v12 = ((v16 as i64) as i128);
        v14 = ((v18 as i64) as i128);
        let _ = sub_cd2c41(&[(a2.wrapping_add(104_i64))]);
        if (v6 == -1_i64) {
            let _ = ((v22.wrapping_add(3_i64)), (v13 as i64));
            let _ = ((v22.wrapping_add(1_i64)), (v12 as i64));
            let _ = ((v22.wrapping_add(0_i64)), 2_i64);
        } else {
            let _ = ((v19.wrapping_add(5_i64)), (v14 as i64));
            let _ = ((v19.wrapping_add(1_i64)), (v12 as i64));
            let _ = ((v19.wrapping_add(3_i64)), (v13 as i64));
            let _ = ((v19.wrapping_add(0_i64)), v6);
            let _ = sub_b4fda0(&[(v20 as i64), v19, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v20 as i64) == 1_i64) {
                let _ = qmemcpy(&[(v22.wrapping_add(1_i64)), v21, 32_i64]);
                let _ = ((v22.wrapping_add(0_i64)), 2_i64);
            } else {
                let _ = sub_eb632c(&[v22, v21]);
            }
            let _ = sub_cd2e37(&[v19]);
        }
        let _ = qmemcpy(&[a1, v22, 272_i64]);
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xcde89d | size=461B | source=crates/kr-net/src/http.rs:256
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:256 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_cde89d(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v11: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec7a83 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v12;
    // __m256i v17;
    // __m256i v20;
    // __m256i v23;
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v16 = (a2.wrapping_add(5_i64));
        v15 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v14 = (a2.wrapping_add(2_i64));
        v13 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        v6 = ((v13 as i64) as i128);
        v7 = v14;
        v8 = (v15 as i64);
        let _ = ((a2.wrapping_add(17_i64)), ((v15 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v16);
        let _ = ((a2.wrapping_add(15_i64)), v7);
        let _ = ((a2.wrapping_add(16_i64)), v8);
        let _ = ((a2.wrapping_add(104_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_cd3bfe(&[v19, (a2.wrapping_add(104_i64)), a3]);
    v9 = v19;
    if (v19 == -2_i64) {
        let _ = (a1, -2_i64);
        result = (3_i64 as i8);
    } else {
        let _ = (0_i64, 0_i64);
        v18 = ((v21 as i64) as i128);
        let _ = sub_cd2c41(&[(a2.wrapping_add(104_i64))]);
        if (v9 == -1_i64) {
            let _ = (0_i64, 0_i64);
        } else {
            v24 = ((v18 as i64) as i128);
            let _ = (0_i64, 0_i64);
            v22 = v9;
            let _ = sub_b4fda0(&[(v25 as i64), v22, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v25 as i64) == 1_i64) {
                let _ = (0_i64, (v26.wrapping_add(0_i64)));
            } else {
                let _ = sub_ec7a83(&[0_i64, v26]);
            }
            let _ = sub_cd2e37(&[v22]);
        }
        v11 = (0_i64 as i128);
        let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
        let _ = (a1, (v11 as i64));
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xeb6142 | size=490B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb6142(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i32 = 0_i32;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb632c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v11 = (a2.wrapping_add(5_i64));
        v10 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v9 = (a2.wrapping_add(2_i64));
        v8 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        let _ = ((a2.wrapping_add(17_i64)), ((v10 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v11);
        let _ = ((a2.wrapping_add(15_i64)), v9);
        let _ = ((a2.wrapping_add(16_i64)), (v10 as i64));
        let _ = ((a2.wrapping_add(104_i64)), (v8 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_eab86d(&[v15, (a2.wrapping_add(104_i64)), a3]);
    v6 = v15;
    if (v15 == -2_i64) {
        let _ = (a1, -1_i64);
        result = (3_i64 as i8);
    } else {
        v13 = ((v17 as i64) as i128);
        v12 = ((v16 as i64) as i128);
        v14 = ((v18 as i64) as i128);
        let _ = sub_ea9a89(&[(a2.wrapping_add(104_i64))]);
        if (v6 == -1_i64) {
            let _ = ((v22.wrapping_add(3_i64)), (v13 as i64));
            let _ = ((v22.wrapping_add(1_i64)), (v12 as i64));
            let _ = ((v22.wrapping_add(0_i64)), 2_i64);
        } else {
            let _ = ((v19.wrapping_add(5_i64)), (v14 as i64));
            let _ = ((v19.wrapping_add(1_i64)), (v12 as i64));
            let _ = ((v19.wrapping_add(3_i64)), (v13 as i64));
            let _ = ((v19.wrapping_add(0_i64)), v6);
            let _ = sub_b4fda0(&[(v20 as i64), v19, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v20 as i64) == 1_i64) {
                let _ = qmemcpy(&[(v22.wrapping_add(1_i64)), v21, 32_i64]);
                let _ = ((v22.wrapping_add(0_i64)), 2_i64);
            } else {
                let _ = sub_eb632c(&[v22, v21]);
            }
            let _ = sub_cd2e37(&[v19]);
        }
        let _ = qmemcpy(&[a1, v22, 272_i64]);
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xeb985a | size=461B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_eb985a(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v11: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eb9a27 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v12;
    // __m256i v17;
    // __m256i v20;
    // __m256i v23;
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v16 = (a2.wrapping_add(5_i64));
        v15 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v14 = (a2.wrapping_add(2_i64));
        v13 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        v6 = ((v13 as i64) as i128);
        v7 = v14;
        v8 = (v15 as i64);
        let _ = ((a2.wrapping_add(17_i64)), ((v15 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v16);
        let _ = ((a2.wrapping_add(15_i64)), v7);
        let _ = ((a2.wrapping_add(16_i64)), v8);
        let _ = ((a2.wrapping_add(104_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_eab86d(&[v19, (a2.wrapping_add(104_i64)), a3]);
    v9 = v19;
    if (v19 == -2_i64) {
        let _ = (a1, -2_i64);
        result = (3_i64 as i8);
    } else {
        let _ = (0_i64, 0_i64);
        v18 = ((v21 as i64) as i128);
        let _ = sub_ea9a89(&[(a2.wrapping_add(104_i64))]);
        if (v9 == -1_i64) {
            let _ = (0_i64, 0_i64);
        } else {
            v24 = ((v18 as i64) as i128);
            let _ = (0_i64, 0_i64);
            v22 = v9;
            let _ = sub_b4fda0(&[(v25 as i64), v22, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v25 as i64) == 1_i64) {
                let _ = (0_i64, (v26.wrapping_add(0_i64)));
            } else {
                let _ = sub_eb9a27(&[0_i64, v26]);
            }
            let _ = sub_cd2e37(&[v22]);
        }
        v11 = (0_i64 as i128);
        let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(2_i64)));
        let _ = (a1, (v11 as i64));
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xecaf7b | size=507B | source=crates/kr-net/src/http.rs:256
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ecaf7b(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i32 = 0_i32;
    let mut v28: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ecb176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v14;
    // __m256i v19;
    // __m256i v22;
    // __m256i v25;
    if ((a2.wrapping_add(2152_i64)) != 0_i64) {
        if ((a2.wrapping_add(2152_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v18 = (a2.wrapping_add(5_i64));
        v17 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v16 = (a2.wrapping_add(2_i64));
        v15 = (a2 as i128);
        let _ = ((a2.wrapping_add(88_i64)), (a2.wrapping_add(72_i64)));
        v6 = ((v15 as i64) as i128);
        v7 = v16;
        v8 = (v17 as i64);
        let _ = ((a2.wrapping_add(17_i64)), ((v17 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(18_i64)), v18);
        let _ = ((a2.wrapping_add(15_i64)), v7);
        let _ = ((a2.wrapping_add(16_i64)), v8);
        let _ = ((a2.wrapping_add(104_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(152_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(21_i64)), v5);
        let _ = ((a2.wrapping_add(2144_i64)), 0_i64);
    }
    let _ = sub_eab86d(&[v21, (a2.wrapping_add(104_i64)), a3]);
    v9 = v21;
    if (v21 == -2_i64) {
        let _ = (a1, 2_i64);
        result = (3_i64 as i8);
    } else {
        let _ = (0_i64, 0_i64);
        v20 = ((v23 as i64) as i128);
        let _ = sub_ea9a89(&[(a2.wrapping_add(104_i64))]);
        if (v9 == -1_i64) {
            let _ = (0_i64, 0_i64);
            v13 = 1_i64;
        } else {
            v26 = ((v20 as i64) as i128);
            let _ = (0_i64, 0_i64);
            v24 = v9;
            let _ = sub_b4fda0(&[(v27 as i64), v24, (a2.wrapping_add(11_i64)), (a2.wrapping_add(12_i64))]);
            if ((v27 as i64) == 1_i64) {
                let _ = (0_i64, (v28.wrapping_add(0_i64)));
                v13 = 1_i64;
            } else {
                let _ = sub_ecb176(&[v13, v28]);
            }
            let _ = sub_cd2e37(&[v24]);
        }
        let _ = ((a1.wrapping_add(32_i64)), (0_i64.wrapping_add(3_i64)));
        v11 = v13;
        v12 = (0_i64.wrapping_add(0_i64));
        let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
        let _ = (a1, v11);
        let _ = ((a1.wrapping_add(8_i64)), v12);
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2152_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xedb09a | size=1076B | source=crates/kr-net/src/http.rs:256
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:256 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_edb09a(mut a1: i64, mut a2: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: bool = false;
    let mut v17: i64 = 0_i64;
    let mut v18: u64 = 0_u64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i128 = 0_i128;
    let mut v28: i64 = 0_i64;
    let mut v29: i64 = 0_i64;
    let mut v3: i64 = 0_i64;
    let mut v30: i64 = 0_i64;
    let mut v31: i32 = 0_i32;
    let mut v32: i64 = 0_i64;
    let mut v33: i128 = 0_i128;
    let mut v34: i64 = 0_i64;
    let mut v35: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4fda0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7b0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaccbd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4197 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4723 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ec4757 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_edb515 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v3 = a1;
                _pc = if ((a2.wrapping_add(2264_i64)) == 0_i64) { 1 } else { 4 };
            }
            1 => {
                v18 = (a2 as u64);
                let _ = ((a2.wrapping_add(2_i64)), (a2.wrapping_add(1_i64)));
                v5 = (a2.wrapping_add(3_i64));
                let _ = ((v26.wrapping_add(0_i64)), (a2.wrapping_add(4_i64)));
                let _ = ((v26.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[(a2.wrapping_add(6_i64)), v29, 24_i64]);
                v6 = ((a2.wrapping_add(7_i64)) as u64);
                v7 = (a2.wrapping_add(8_i64));
                let _ = sub_ec4723(&[(0_i64.wrapping_add(9_i64)), 0_i64]);
                let _ = sub_ec4757(&[0_i64, (0_i64.wrapping_add(9_i64))]);
                v8 = v7;
                v35 = 144680345676153346_i64;
                let _ = ((v34.wrapping_add(1_i64)), 0_i64);
                v4 = (a2.wrapping_add(13_i64));
                let _ = ((a2.wrapping_add(13_i64)), (v33 as i64));
                let _ = ((a2.wrapping_add(17_i64)), (v34.wrapping_add(2_i64)));
                let _ = ((a2.wrapping_add(18_i64)), v35);
                let _ = ((a2.wrapping_add(15_i64)), v34);
                let _ = ((a2.wrapping_add(19_i64)), (v18 as i64));
                let _ = ((a2.wrapping_add(20_i64)), (v6 as i64));
                let _ = ((a2.wrapping_add(21_i64)), v8);
                v9 = 0_i64;
                let _ = ((a2.wrapping_add(22_i64)), 0_i64);
                let _ = ((a2.wrapping_add(23_i64)), 28_i64);
                v17 = (a2.wrapping_add(282_i64));
                let _ = ((a2.wrapping_add(2256_i64)), 0_i64);
                v3 = a1;
                v10 = (_mm_unpacklo_epi64(&[(v18 as i64), (v6 as i64)]) as i128);
                v11 = 28_i64;
                _pc = 2;
            }
            2 => {
                v23 = (a2.wrapping_add(18_i64));
                v22 = ((a2.wrapping_add(8_i64)) as i128);
                v20 = (v4 as i128);
                v21 = (v4.wrapping_add(2_i64));
                let _ = ((a2.wrapping_add(24_i64)), v9);
                let _ = ((a2.wrapping_add(25_i64)), v11);
                let _ = ((a2.wrapping_add(30_i64)), ((v22 as i64).wrapping_add(1_i64)));
                let _ = ((a2.wrapping_add(31_i64)), v23);
                let _ = ((a2.wrapping_add(28_i64)), v21);
                let _ = ((a2.wrapping_add(29_i64)), (v22 as i64));
                let _ = ((a2.wrapping_add(13_i64)), (v20 as i64));
                let _ = ((a2.wrapping_add(16_i64)), (v10 as i64));
                let _ = ((a2.wrapping_add(34_i64)), v8);
                let _ = ((a2.wrapping_add(2248_i64)), 0_i64);
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if ((a2.wrapping_add(2264_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v17 = (a2.wrapping_add(282_i64));
                v4 = (a2.wrapping_add(13_i64));
                _pc = if ((a2.wrapping_add(2256_i64)) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                v10 = (_mm_loadu_si128(&[(a2.wrapping_add(19_i64))]) as i128);
                v8 = (a2.wrapping_add(21_i64));
                v9 = (a2.wrapping_add(22_i64));
                v11 = (a2.wrapping_add(23_i64));
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((a2.wrapping_add(2256_i64)) != 3_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_eab86d(&[0_i64, (0_i64.wrapping_add(26_i64))]);
                v12 = (v29.wrapping_add(0_i64));
                _pc = if ((v29.wrapping_add(0_i64)) == -2_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = (v17, 3_i64);
                _pc = 27;
            }
            14 => {
                v25 = ((v29.wrapping_add(3_i64)) as i128);
                v24 = ((v29.wrapping_add(1_i64)) as i128);
                v27 = ((v29.wrapping_add(5_i64)) as i128);
                let _ = sub_ea9a89(&[(0_i64.wrapping_add(26_i64))]);
                _pc = if (v12 == -1_i64) { 15 } else { 16 };
            }
            15 => {
                v14 = (_mm_load_si128(&[(v24 as i64)]) as i128);
                let _ = ((v26.wrapping_add(3_i64)), (v25 as i64));
                let _ = ((v26.wrapping_add(1_i64)), (v14 as i64));
                let _ = ((v26.wrapping_add(0_i64)), -1_i64);
                _pc = 23;
            }
            16 => {
                let _ = ((v30.wrapping_add(5_i64)), (v27 as i64));
                let _ = ((v30.wrapping_add(1_i64)), _mm_load_si128(&[(v24 as i64)]));
                let _ = ((v30.wrapping_add(3_i64)), (v25 as i64));
                let _ = ((v30.wrapping_add(0_i64)), v12);
                let _ = sub_b4fda0(&[0_i64, 0_i64, (0_i64.wrapping_add(24_i64)), (0_i64.wrapping_add(25_i64))]);
                _pc = if ((v31 as i64) == 1_i64) { 17 } else { 18 };
            }
            17 => {
                v13 = (_mm_loadu_si128(&[v32]) as i128);
                let _ = ((v26.wrapping_add(3_i64)), (v32.wrapping_add(1_i64)));
                let _ = ((v26.wrapping_add(1_i64)), (v13 as i64));
                let _ = ((v26.wrapping_add(0_i64)), -1_i64);
                _pc = 22;
            }
            18 => {
                let _ = sub_edb515(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                _pc = if ((v29.wrapping_add(0_i64)) == -1_i64) { 19 } else { 20 };
            }
            19 => {
                v28 = (v29.wrapping_add(1_i64));
                let _ = sub_eaccbd(&[(0_i64.wrapping_add(2_i64)), 0_i64]);
                let _ = sub_cd7b0d(&[0_i64]);
                let _ = ((v26.wrapping_add(1_i64)), 2_i64);
                let _ = ((v26.wrapping_add(0_i64)), -1_i64);
                _pc = 21;
            }
            20 => {
                let _ = qmemcpy(&[v26, v29, 0_i64]);
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                let _ = sub_cd2e37(&[0_i64]);
                _pc = 23;
            }
            23 => {
                let _ = qmemcpy(&[v3, v26, 72_i64]);
                v15 = ((if (v3 == -2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (v17, 1_i64);
                _pc = if (!((v15 as i64) != 0_i64)) { 24 } else { 26 };
            }
            24 => {
                let _ = sub_ec4197(&[0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(6_i64)), (0_i64.wrapping_add(7_i64))]);
                result = (1_i64 as i8);
                _pc = 28;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (v3, -2_i64);
                result = (3_i64 as i8);
                _pc = 28;
            }
            28 => {
                let _ = ((a2.wrapping_add(2264_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            29 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xce28bb | size=650B | source=crates/kr-net/src/http.rs:261
// attributed_module=kr_net::api::routes | attr_crate=kr-net | attr_source=crates/kr-net/src/api/routes.rs:275 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ce28bb(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i128 = 0_i128;
    let mut v14: bool = false;
    let mut v16: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i128 = 0_i128;
    let mut v24: i64 = 0_i64;
    let mut v26: i128 = 0_i128;
    let mut v27: i64 = 0_i64;
    let mut v29: i128 = 0_i128;
    let mut v30: i32 = 0_i32;
    let mut v31: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: u64 = 0_u64;
    let mut v8: i128 = 0_i128;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdcc9f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ecb176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                // __m256i v17;
                // __m256i v18;
                // __m256i v25;
                // __m256i v28;
                _pc = if ((a2.wrapping_add(2136_i64)) == 0_i64) { 1 } else { 4 };
            }
            1 => {
                v7 = (a2 as u64);
                let _ = ((a2.wrapping_add(1_i64)), -1_i64);
                v6 = (a2.wrapping_add(1_i64));
                let _ = ((a2.wrapping_add(2_i64)), 0_i64);
                let _ = ((a2.wrapping_add(6_i64)), 144680345676153346_i64);
                let _ = ((a2.wrapping_add(7_i64)), (v7 as i64));
                let _ = ((a2.wrapping_add(8_i64)), 0_i64);
                let _ = ((a2.wrapping_add(9_i64)), 13_i64);
                v5 = (a2.wrapping_add(266_i64));
                let _ = ((a2.wrapping_add(2128_i64)), 0_i64);
                v8 = (_mm_unpacklo_epi64(&[(v7 as i64), 0_i64]) as i128);
                v9 = 13_i64;
                _pc = 2;
            }
            2 => {
                v22 = (a2.wrapping_add(6_i64));
                v21 = ((a2.wrapping_add(2_i64)) as i128);
                v20 = (v6.wrapping_add(2_i64));
                v19 = (v6 as i128);
                v10 = ((v19 as i64) as i128);
                let _ = ((a2.wrapping_add(14_i64)), ((v21 as i64).wrapping_add(1_i64)));
                let _ = ((a2.wrapping_add(15_i64)), v22);
                let _ = ((a2.wrapping_add(12_i64)), v20);
                let _ = ((a2.wrapping_add(13_i64)), (v21 as i64));
                let _ = ((a2.wrapping_add(5_i64)), (v10 as i64));
                let _ = ((a2.wrapping_add(8_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(18_i64)), v9);
                let _ = ((a2.wrapping_add(2120_i64)), 0_i64);
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if ((a2.wrapping_add(2136_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v5 = (a2.wrapping_add(266_i64));
                v6 = (a2.wrapping_add(1_i64));
                _pc = if ((a2.wrapping_add(2128_i64)) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                v8 = (_mm_loadu_si128(&[(a2.wrapping_add(7_i64))]) as i128);
                v9 = (a2.wrapping_add(9_i64));
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((a2.wrapping_add(2128_i64)) != 3_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_cd3bfe(&[v24, (a2.wrapping_add(10_i64)), a3]);
                v11 = v24;
                _pc = if (v24 == -2_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = (v5, 3_i64);
                _pc = 24;
            }
            14 => {
                let _ = (0_i64, 0_i64);
                v23 = ((v26 as i64) as i128);
                let _ = sub_cd2c41(&[(a2.wrapping_add(10_i64))]);
                _pc = if (v11 == -1_i64) { 15 } else { 16 };
            }
            15 => {
                let _ = (0_i64, 0_i64);
                v16 = 1_i64;
                _pc = 20;
            }
            16 => {
                v29 = ((v23 as i64) as i128);
                let _ = (0_i64, 0_i64);
                v27 = v11;
                let _ = sub_b4f3e0(&[(v30 as i64)]);
                _pc = if ((v30 as i64) == 1_i64) { 17 } else { 18 };
            }
            17 => {
                let _ = (0_i64, (v31.wrapping_add(0_i64)));
                v16 = 1_i64;
                _pc = 19;
            }
            18 => {
                let _ = sub_ecb176(&[v16, v31]);
                _pc = 19;
            }
            19 => {
                let _ = sub_cd2e37(&[v27]);
                _pc = 20;
            }
            20 => {
                v12 = (0_i64.wrapping_add(0_i64));
                v13 = (_mm_loadu_si128(&[(0_i64.wrapping_add(1_i64))]) as i128);
                let _ = ((a1.wrapping_add(0_i64)), v16);
                let _ = ((a1.wrapping_add(1_i64)), v12);
                let _ = (((a1.wrapping_add(2_i64)).wrapping_add(0_i64)), (0_i64.wrapping_add(3_i64)));
                let _ = ((a1.wrapping_add(1_i64)), (v13 as i64));
                v14 = ((if ((a1.wrapping_add(0_i64)) == 2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (v5, 1_i64);
                _pc = if (!((v14 as i64) != 0_i64)) { 21 } else { 23 };
            }
            21 => {
                let _ = sub_cdcc9f(&[v6]);
                result = (1_i64 as i8);
                _pc = 25;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                let _ = ((a1.wrapping_add(0_i64)), 2_i64);
                result = (3_i64 as i8);
                _pc = 25;
            }
            25 => {
                let _ = ((a2.wrapping_add(2136_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            26 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xce4c7e | size=1483B | source=crates/kr-net/src/http.rs:261
// attributed_module=kr_net::api::routes | attr_crate=kr-net | attr_source=crates/kr-net/src/api/routes.rs:49 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ce4c7e(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: f64 = 0.0_f64;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i64 = 0_i64;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v23: u64 = 0_u64;
    let mut v24: i128 = 0_i128;
    let mut v25: i128 = 0_i128;
    let mut v26: i64 = 0_i64;
    let mut v27: i64 = 0_i64;
    let mut v28: i128 = 0_i128;
    let mut v29: i128 = 0_i128;
    let mut v30: bool = false;
    let mut v32: i64 = 0_i64;
    let mut v33: f64 = 0.0_f64;
    let mut v34: i8 = 0_i8;
    let mut v35: i64 = 0_i64;
    let mut v36: i64 = 0_i64;
    let mut v37: u64 = 0_u64;
    let mut v38: i64 = 0_i64;
    let mut v39: i64 = 0_i64;
    let mut v40: i64 = 0_i64;
    let mut v41: i128 = 0_i128;
    let mut v42: i128 = 0_i128;
    let mut v43: i128 = 0_i128;
    let mut v44: i128 = 0_i128;
    let mut v45: i64 = 0_i64;
    let mut v46: i128 = 0_i128;
    let mut v47: i64 = 0_i64;
    let mut v48: i128 = 0_i128;
    let mut v49: i64 = 0_i64;
    let mut v5: i32 = 0_i32;
    let mut v50: i128 = 0_i128;
    let mut v51: i64 = 0_i64;
    let mut v52: i64 = 0_i64;
    let mut v53: i32 = 0_i32;
    let mut v54: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: u64 = 0_u64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_13a453f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_21d540 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44f69f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_44ff8d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd545e = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd549c = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7b0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdcc9f = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cdd7c8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1fb9 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce1fd5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce203b = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce526a = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ce53b3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba0c5 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eba240 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v5 = ((a2.wrapping_add(2200_i64)) as i32);
                v38 = a1;
                _pc = if ((v5 as i64) != 0_i64) { 1 } else { 28 };
            }
            1 => {
                _pc = if ((v5 as i64) != 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 3;
            }
            3 => {
                v6 = (a2.wrapping_add(2136_i64));
                v7 = (a2.wrapping_add(16_i64));
                _pc = if ((a2.wrapping_add(2136_i64)) != 0_i64) { 4 } else { 25 };
            }
            4 => {
                _pc = if ((a2.wrapping_add(2136_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                _pc = 7;
            }
            7 => {
                let _ = sub_cd3bfe(&[v39, (a2.wrapping_add(88_i64)), a3]);
                v26 = (v39.wrapping_add(0_i64));
                _pc = if ((v39.wrapping_add(0_i64)) == -2_i64) { 8 } else { 9 };
            }
            8 => {
                let _ = (v6, 3_i64);
                v27 = v38;
                _pc = 23;
            }
            9 => {
                v42 = ((v39.wrapping_add(3_i64)) as i128);
                v41 = ((v39.wrapping_add(1_i64)) as i128);
                v50 = ((v39.wrapping_add(5_i64)) as i128);
                let _ = sub_cd2c41(&[(a2.wrapping_add(88_i64))]);
                _pc = if (v26 == -1_i64) { 10 } else { 11 };
            }
            10 => {
                v29 = (_mm_load_si128(&[(v41 as i64)]) as i128);
                let _ = ((v40.wrapping_add(3_i64)), (v42 as i64));
                let _ = ((v40.wrapping_add(1_i64)), (v29 as i64));
                let _ = ((v40.wrapping_add(0_i64)), 2_i64);
                _pc = 18;
            }
            11 => {
                let _ = ((v52.wrapping_add(5_i64)), (v50 as i64));
                let _ = ((v52.wrapping_add(1_i64)), _mm_load_si128(&[(v41 as i64)]));
                let _ = ((v52.wrapping_add(3_i64)), (v42 as i64));
                let _ = ((v52.wrapping_add(0_i64)), v26);
                let _ = sub_b4f3e0(&[(v53 as i64)]);
                _pc = if ((v53 as i64) == 1_i64) { 12 } else { 13 };
            }
            12 => {
                v28 = (_mm_loadu_si128(&[v54]) as i128);
                let _ = ((v40.wrapping_add(3_i64)), (v54.wrapping_add(1_i64)));
                let _ = ((v40.wrapping_add(1_i64)), (v28 as i64));
                let _ = ((v40.wrapping_add(0_i64)), 2_i64);
                _pc = 17;
            }
            13 => {
                let _ = sub_ce53b3(&[v39, v54]);
                let _ = sub_cd6a26(&[v54]);
                _pc = if ((((v39.wrapping_add(0_i64)) as u32) as i64) == 2_i64) { 14 } else { 15 };
            }
            14 => {
                v51 = (v39.wrapping_add(1_i64));
                let _ = sub_cdd7c8(&[(v40.wrapping_add(2_i64)), v51]);
                let _ = sub_cd7b0d(&[v51]);
                let _ = ((v40.wrapping_add(1_i64)), 2_i64);
                let _ = ((v40.wrapping_add(0_i64)), 2_i64);
                _pc = 16;
            }
            15 => {
                let _ = qmemcpy(&[v40, v39, 0_i64]);
                _pc = 16;
            }
            16 => {
                _pc = 17;
            }
            17 => {
                let _ = sub_cd2e37(&[v52]);
                _pc = 18;
            }
            18 => {
                v27 = v38;
                let _ = qmemcpy(&[v38, v40, 72_i64]);
                v30 = ((if (v27 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (v6, 1_i64);
                _pc = if (!((v30 as i64) != 0_i64)) { 19 } else { 22 };
            }
            19 => {
                let _ = sub_cdcc9f(&[v7]);
                let _ = sub_3f795d(&[(a2.wrapping_add(2168_i64)), (a2.wrapping_add(2176_i64))]);
                result = (1_i64 as i8);
                _pc = 20;
            }
            20 => {
                let _ = ((a2.wrapping_add(2200_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                let _ = (v27, -1_i64);
                result = (3_i64 as i8);
                _pc = 20;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                v13 = (_mm_loadu_si128(&[(a2.wrapping_add(64_i64))]) as i128);
                v14 = (a2.wrapping_add(80_i64));
                _pc = 26;
            }
            26 => {
                v49 = (a2.wrapping_add(56_i64));
                v48 = ((a2.wrapping_add(40_i64)) as i128);
                v47 = (v7.wrapping_add(2_i64));
                v46 = (v7 as i128);
                v25 = ((v46 as i64) as i128);
                let _ = ((a2.wrapping_add(120_i64)), ((v48 as i64).wrapping_add(1_i64)));
                let _ = ((a2.wrapping_add(128_i64)), v49);
                let _ = ((a2.wrapping_add(104_i64)), v47);
                let _ = ((a2.wrapping_add(112_i64)), (v48 as i64));
                let _ = ((a2.wrapping_add(88_i64)), (v25 as i64));
                let _ = ((a2.wrapping_add(136_i64)), (v13 as i64));
                let _ = ((a2.wrapping_add(152_i64)), v14);
                let _ = ((a2.wrapping_add(2128_i64)), 0_i64);
                _pc = 7;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                v8 = ((a2.wrapping_add(2192_i64)) as u64);
                let _ = (a2, (a2.wrapping_add(2144_i64)));
                v37 = ((a2.wrapping_add(2160_i64)) as u64);
                v9 = (a2.wrapping_add(2201_i64));
                v10 = malloc(&[128_i64]);
                _pc = if (v10 != 0_i64) { 29 } else { 51 };
            }
            29 => {
                let _ = ((v40.wrapping_add(0_i64)), 128_i64);
                let _ = ((v40.wrapping_add(1_i64)), v10);
                let _ = ((v52.wrapping_add(0_i64)), v40);
                let _ = sub_ce1fd5(&[v39, v52, (v9.wrapping_add(1_i64)), v40]);
                _pc = if ((((v39.wrapping_add(0_i64)) as u8) as i64) == 2_i64) { 30 } else { 31 };
            }
            30 => {
                v11 = (v39.wrapping_add(1_i64));
                _pc = 49;
            }
            31 => {
                let _ = ((v35.wrapping_add(3_i64)), ((((v39.wrapping_add(0_i64)) as u64) >> 32) as i64));
                let _ = (v35, (v39.wrapping_add(1_i64)));
                v15 = (v39.wrapping_add(1_i64));
                v34 = ((v39.wrapping_add(0_i64)) as i8);
                v36 = (v39.wrapping_add(1_i64));
                _pc = if ((((v39.wrapping_add(0_i64)) as u8) as i64) != 1_i64) { 32 } else { 48 };
            }
            32 => {
                _pc = if ((v35.wrapping_add(0_i64)) != 1_i64) { 33 } else { 34 };
            }
            33 => {
                let _ = sub_13a453f(&[(v39.wrapping_add(1_i64)), 0_i64, 0_i64]);
                _pc = 34;
            }
            34 => {
                let _ = ((v35.wrapping_add(0_i64)), 2_i64);
                let _ = sub_eba0c5(&[v15, 0_i64, 10_i64]);
                let _ = sub_13a453f(&[v15, 0_i64, 0_i64]);
                _pc = if ((((v37 as i64).wrapping_shr((52_i64 as u32))) & 2047_i64) == 2047_i64) { 35 } else { 36 };
            }
            35 => {
                v16 = v15;
                v17 = 0_i64;
                v18 = 0_i64;
                _pc = 37;
            }
            36 => {
                v19 = sub_eba240(&[v39]);
                v16 = v15;
                v18 = (v19.wrapping_add(v20));
                v17 = v19;
                _pc = 37;
            }
            37 => {
                let _ = sub_13a453f(&[v16, v17, v18]);
                _pc = if (v9 != 0_i64) { 38 } else { 41 };
            }
            38 => {
                let _ = sub_44ff8d(&[(v34 as i64), 0_i64, 20_i64]);
                _pc = if ((v34 as i64) == 1_i64) { 39 } else { 40 };
            }
            39 => {
                let _ = sub_172620(&[0_i64, 40_i64, 0_i64]);
                _pc = 40;
            }
            40 => {
                v21 = v36;
                let _ = sub_44f69f(&[v21, 0_i64, 4_i64]);
                _pc = 41;
            }
            41 => {
                let _ = sub_ce203b(&[(v34 as i64)]);
                v22 = (v40.wrapping_add(0_i64));
                v11 = (v40.wrapping_add(1_i64));
                _pc = if ((v40.wrapping_add(0_i64)) != -1_i64) { 42 } else { 45 };
            }
            42 => {
                let _ = qmemcpy(&[v39, v40, 24_i64]);
                v43 = ((v40.wrapping_add(1_i64)) as i128);
                _pc = 43;
            }
            43 => {
                let _ = ((v40.wrapping_add(0_i64)), a2);
                let _ = ((v40.wrapping_add(1_i64)), 0_i64);
                let _ = sub_cd549c(&[v39, 0_i64, v40]);
                let _ = qmemcpy(&[(a2.wrapping_add(2168_i64)), v39, 24_i64]);
                v23 = ((a2.wrapping_add(2176_i64)) as u64);
                v14 = (a2.wrapping_add(2184_i64));
                v45 = 144680345676153346_i64;
                v44 = (0_i64 as i128);
                v7 = (a2.wrapping_add(16_i64));
                let _ = ((a2.wrapping_add(16_i64)), v22);
                v24 = ((v44 as i64) as i128);
                let _ = ((a2.wrapping_add(24_i64)), (v43 as i64));
                let _ = ((a2.wrapping_add(40_i64)), (v24 as i64));
                let _ = ((a2.wrapping_add(56_i64)), v45);
                let _ = ((a2.wrapping_add(64_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(72_i64)), (v23 as i64));
                let _ = ((a2.wrapping_add(80_i64)), v14);
                v6 = (a2.wrapping_add(2136_i64));
                let _ = ((a2.wrapping_add(2136_i64)), 0_i64);
                v13 = (_mm_unpacklo_epi64(&[(v8 as i64), (v23 as i64)]) as i128);
                _pc = 26;
            }
            44 => {
                _pc = 45;
            }
            45 => {
                _pc = 46;
            }
            46 => {
                let _ = ((v39.wrapping_add(1_i64)), v11);
                let _ = ((v39.wrapping_add(0_i64)), -1_i64);
                let _ = sub_ce1fb9(&[(v12 as i64)]);
                v22 = -1_i64;
                _pc = 43;
            }
            47 => {
                _pc = 48;
            }
            48 => {
                v11 = sub_21d540(&[]);
                _pc = 49;
            }
            49 => {
                let _ = sub_3f795d(&[(v40.wrapping_add(0_i64)), (v40.wrapping_add(1_i64))]);
                _pc = 46;
            }
            50 => {
                _pc = 51;
            }
            51 => {
                v33 = (sub_16c973(&[1_i64, 128_i64]) as f64);
                _pc = if (v32 == 2_i64) { 52 } else { 54 };
            }
            52 => {
                return (sub_cd545e(&[(v32.wrapping_add(2_i64)), (v33 as i64)]) as i8);
            }
            53 => {
                _pc = 56;
            }
            54 => {
                return (sub_ce526a(&[(v33 as i64)]) as i8);
            }
            55 => {
                _pc = 56;
            }
            56 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}

// evidence=ida-playable | addr=0xce6e4d | size=452B | source=crates/kr-net/src/http.rs:261
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ce6e4d(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i128 = 0_i128;
    let mut v11: i64 = 0_i64;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i32 = 0_i32;
    let mut v25: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2c41 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd3bfe = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed07ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(2120_i64)) != 0_i64) {
        if ((a2.wrapping_add(2120_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v17 = (a2.wrapping_add(5_i64));
        v16 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v14 = (a2 as i128);
        v6 = ((v14 as i64) as i128);
        v15 = (a2.wrapping_add(2_i64));
        let _ = ((a2.wrapping_add(13_i64)), ((v16 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(14_i64)), v17);
        let _ = ((a2.wrapping_add(11_i64)), v15);
        let _ = ((a2.wrapping_add(12_i64)), (v16 as i64));
        let _ = ((a2.wrapping_add(72_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(120_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(17_i64)), v5);
        let _ = ((a2.wrapping_add(2112_i64)), 0_i64);
    }
    let _ = sub_cd3bfe(&[v19, (a2.wrapping_add(72_i64)), a3]);
    v7 = v19;
    if (v19 == -2_i64) {
        let _ = (a1, -2_i64);
        result = (3_i64 as i8);
    } else {
        v13 = ((v21 as i64) as i128);
        v12 = ((v20 as i64) as i128);
        v18 = ((v22 as i64) as i128);
        let _ = sub_cd2c41(&[(a2.wrapping_add(72_i64))]);
        if (v7 == -1_i64) {
            let _ = ((v11.wrapping_add(24_i64)), (v13 as i64));
            let _ = ((v11.wrapping_add(8_i64)), (v12 as i64));
            let _ = (v11, -1_i64);
        } else {
            let _ = ((v23.wrapping_add(5_i64)), (v18 as i64));
            let _ = ((v23.wrapping_add(1_i64)), (v12 as i64));
            let _ = ((v23.wrapping_add(3_i64)), (v13 as i64));
            let _ = ((v23.wrapping_add(0_i64)), v7);
            let _ = sub_b4f3e0(&[(v24 as i64)]);
            if ((v24 as i64) == 1_i64) {
                let _ = qmemcpy(&[(v11.wrapping_add(8_i64)), v25, 32_i64]);
                let _ = (v11, -1_i64);
            } else {
                let _ = sub_ed07ab(&[v11, v25]);
            }
            let _ = sub_cd2e37(&[v23]);
        }
        v9 = (v11 as i128);
        v10 = ((v11.wrapping_add(16_i64)) as i128);
        let _ = ((a1.wrapping_add(32_i64)), (v11.wrapping_add(32_i64)));
        let _ = ((a1.wrapping_add(16_i64)), (v10 as i64));
        let _ = (a1, (v9 as i64));
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2120_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xecbac4 | size=470B | source=crates/kr-net/src/http.rs:261
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ecbac4(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v24: i128 = 0_i128;
    let mut v25: i32 = 0_i32;
    let mut v26: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i128 = 0_i128;
    let mut v7: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ecb176 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    // __m256i v12;
    // __m256i v13;
    // __m256i v20;
    // __m256i v23;
    if ((a2.wrapping_add(2120_i64)) != 0_i64) {
        if ((a2.wrapping_add(2120_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v17 = (a2.wrapping_add(5_i64));
        v16 = ((a2.wrapping_add(24_i64)) as i128);
        v5 = (a2.wrapping_add(8_i64));
        v14 = (a2 as i128);
        v6 = ((v14 as i64) as i128);
        v15 = (a2.wrapping_add(2_i64));
        let _ = ((a2.wrapping_add(13_i64)), ((v16 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(14_i64)), v17);
        let _ = ((a2.wrapping_add(11_i64)), v15);
        let _ = ((a2.wrapping_add(12_i64)), (v16 as i64));
        let _ = ((a2.wrapping_add(72_i64)), (v6 as i64));
        let _ = ((a2.wrapping_add(120_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(17_i64)), v5);
        let _ = ((a2.wrapping_add(2112_i64)), 0_i64);
    }
    let _ = sub_eab86d(&[v19, (a2.wrapping_add(72_i64)), a3]);
    v7 = v19;
    if (v19 == -2_i64) {
        let _ = (a1, 2_i64);
        result = (3_i64 as i8);
    } else {
        let _ = (0_i64, 0_i64);
        v18 = ((v21 as i64) as i128);
        let _ = sub_ea9a89(&[(a2.wrapping_add(72_i64))]);
        if (v7 == -1_i64) {
            let _ = (0_i64, 0_i64);
            v11 = 1_i64;
        } else {
            v24 = ((v18 as i64) as i128);
            let _ = (0_i64, 0_i64);
            v22 = v7;
            let _ = sub_b4f3e0(&[(v25 as i64)]);
            if ((v25 as i64) == 1_i64) {
                let _ = (0_i64, (v26.wrapping_add(0_i64)));
                v11 = 1_i64;
            } else {
                let _ = sub_ecb176(&[v11, v26]);
            }
            let _ = sub_cd2e37(&[v22]);
        }
        let _ = ((a1.wrapping_add(32_i64)), (0_i64.wrapping_add(3_i64)));
        v9 = v11;
        v10 = (0_i64.wrapping_add(0_i64));
        let _ = ((a1.wrapping_add(16_i64)), (0_i64.wrapping_add(1_i64)));
        let _ = (a1, v9);
        let _ = ((a1.wrapping_add(8_i64)), v10);
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2120_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xed05e7 | size=452B | source=crates/kr-net/src/http.rs:261
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:261 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ed05e7(mut a1: i64, mut a2: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: i128 = 0_i128;
    let mut v14: i64 = 0_i64;
    let mut v15: i128 = 0_i128;
    let mut v16: i64 = 0_i64;
    let mut v17: i128 = 0_i128;
    let mut v18: i64 = 0_i64;
    let mut v19: i128 = 0_i128;
    let mut v20: i128 = 0_i128;
    let mut v21: i128 = 0_i128;
    let mut v22: i64 = 0_i64;
    let mut v23: i32 = 0_i32;
    let mut v24: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i128 = 0_i128;
    let mut v6: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed07ab = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    if ((a2.wrapping_add(2120_i64)) != 0_i64) {
        if ((a2.wrapping_add(2120_i64)) != 3_i64) {
            let _ = sub_1728f0(&[0_i64]);
        }
    } else {
        v16 = (a2.wrapping_add(5_i64));
        v15 = ((a2.wrapping_add(24_i64)) as i128);
        v4 = (a2.wrapping_add(8_i64));
        v13 = (a2 as i128);
        v5 = ((v13 as i64) as i128);
        v14 = (a2.wrapping_add(2_i64));
        let _ = ((a2.wrapping_add(13_i64)), ((v15 as i64).wrapping_add(1_i64)));
        let _ = ((a2.wrapping_add(14_i64)), v16);
        let _ = ((a2.wrapping_add(11_i64)), v14);
        let _ = ((a2.wrapping_add(12_i64)), (v15 as i64));
        let _ = ((a2.wrapping_add(72_i64)), (v5 as i64));
        let _ = ((a2.wrapping_add(120_i64)), (a2.wrapping_add(3_i64)));
        let _ = ((a2.wrapping_add(17_i64)), v4);
        let _ = ((a2.wrapping_add(2112_i64)), 0_i64);
    }
    let _ = sub_eab86d(&[0_i64, (0_i64.wrapping_add(72_i64))]);
    v6 = v18;
    if (v18 == -2_i64) {
        let _ = (a1, -2_i64);
        result = (3_i64 as i8);
    } else {
        v12 = ((v20 as i64) as i128);
        v11 = ((v19 as i64) as i128);
        v17 = ((v21 as i64) as i128);
        let _ = sub_ea9a89(&[(0_i64.wrapping_add(72_i64))]);
        if (v6 == -1_i64) {
            let _ = ((v10.wrapping_add(24_i64)), (v12 as i64));
            let _ = ((v10.wrapping_add(8_i64)), (v11 as i64));
            let _ = (v10, -1_i64);
        } else {
            let _ = ((v22.wrapping_add(5_i64)), (v17 as i64));
            let _ = ((v22.wrapping_add(1_i64)), (v11 as i64));
            let _ = ((v22.wrapping_add(3_i64)), (v12 as i64));
            let _ = ((v22.wrapping_add(0_i64)), v6);
            let _ = sub_b4f3e0(&[0_i64]);
            if ((v23 as i64) == 1_i64) {
                let _ = qmemcpy(&[(v10.wrapping_add(8_i64)), v24, 32_i64]);
                let _ = (v10, -1_i64);
            } else {
                let _ = sub_ed07ab(&[0_i64, 0_i64]);
            }
            let _ = sub_cd2e37(&[0_i64]);
        }
        v8 = (v10 as i128);
        v9 = ((v10.wrapping_add(16_i64)) as i128);
        let _ = ((a1.wrapping_add(32_i64)), (v10.wrapping_add(32_i64)));
        let _ = ((a1.wrapping_add(16_i64)), (v9 as i64));
        let _ = (a1, (v8 as i64));
        result = (1_i64 as i8);
    }
    let _ = ((a2.wrapping_add(2120_i64)), (result as i64));
    return ((result as i64) as i8);
    0_i8
}

// evidence=ida-playable | addr=0xed7fc3 | size=865B | source=crates/kr-net/src/http.rs:261
// attributed_module=kr_net::http | attr_crate=kr-net | attr_source=crates/kr-net/src/http.rs:261 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_ed7fc3(mut a1: i64, mut a2: i64) -> i8 {
    let mut result: i8 = 0_i8;
    let mut v10: i64 = 0_i64;
    let mut v11: i128 = 0_i128;
    let mut v12: i128 = 0_i128;
    let mut v13: bool = false;
    let mut v15: i64 = 0_i64;
    let mut v16: i128 = 0_i128;
    let mut v17: i128 = 0_i128;
    let mut v18: i128 = 0_i128;
    let mut v19: i64 = 0_i64;
    let mut v20: i128 = 0_i128;
    let mut v21: i64 = 0_i64;
    let mut v22: i128 = 0_i128;
    let mut v23: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v27: i32 = 0_i32;
    let mut v28: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    let mut v8: i128 = 0_i128;
    let mut v9: i128 = 0_i128;
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3f795d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_b4f3e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd2e37 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd6a26 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_cd7b0d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ea9a89 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eab86d = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eaccbd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_eacd58 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ebead3 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_ed8370 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if ((a2.wrapping_add(2192_i64)) == 0_i64) { 1 } else { 4 };
            }
            1 => {
                v5 = (a2 as u64);
                let _ = ((a2.wrapping_add(3_i64)), (a2.wrapping_add(1_i64)));
                let _ = ((v24.wrapping_add(0_i64)), (a2.wrapping_add(3_i64)));
                let _ = ((v24.wrapping_add(1_i64)), 0_i64);
                let _ = sub_eacd58(&[0_i64, 0_i64]);
                let _ = qmemcpy(&[(a2.wrapping_add(5_i64)), v25, 24_i64]);
                v6 = ((a2.wrapping_add(6_i64)) as u64);
                v7 = (a2.wrapping_add(7_i64));
                v4 = (a2.wrapping_add(8_i64));
                let _ = ((a2.wrapping_add(8_i64)), -1_i64);
                let _ = ((a2.wrapping_add(11_i64)), 0_i64);
                let _ = ((a2.wrapping_add(13_i64)), 144680345676153346_i64);
                let _ = ((a2.wrapping_add(14_i64)), (v5 as i64));
                let _ = ((a2.wrapping_add(15_i64)), (v6 as i64));
                let _ = ((a2.wrapping_add(16_i64)), v7);
                v15 = (a2.wrapping_add(273_i64));
                let _ = ((a2.wrapping_add(2184_i64)), 0_i64);
                v8 = (_mm_unpacklo_epi64(&[(v5 as i64), (v6 as i64)]) as i128);
                _pc = 2;
            }
            2 => {
                v21 = (a2.wrapping_add(13_i64));
                v20 = ((a2.wrapping_add(11_i64)) as i128);
                v19 = (v4.wrapping_add(2_i64));
                v18 = (v4 as i128);
                v9 = ((v18 as i64) as i128);
                let _ = ((a2.wrapping_add(21_i64)), ((v20 as i64).wrapping_add(1_i64)));
                let _ = ((a2.wrapping_add(22_i64)), v21);
                let _ = ((a2.wrapping_add(19_i64)), v19);
                let _ = ((a2.wrapping_add(20_i64)), (v20 as i64));
                let _ = ((a2.wrapping_add(17_i64)), (v9 as i64));
                let _ = ((a2.wrapping_add(23_i64)), (v8 as i64));
                let _ = ((a2.wrapping_add(25_i64)), v7);
                let _ = ((a2.wrapping_add(2176_i64)), 0_i64);
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if ((a2.wrapping_add(2192_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v15 = (a2.wrapping_add(273_i64));
                v4 = (a2.wrapping_add(8_i64));
                _pc = if ((a2.wrapping_add(2184_i64)) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                v8 = (_mm_loadu_si128(&[(a2.wrapping_add(7_i64))]) as i128);
                v7 = (a2.wrapping_add(16_i64));
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((a2.wrapping_add(2184_i64)) != 3_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_eab86d(&[0_i64, (0_i64.wrapping_add(17_i64))]);
                v10 = (v25.wrapping_add(0_i64));
                _pc = if ((v25.wrapping_add(0_i64)) == -2_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = (v15, 3_i64);
                _pc = 27;
            }
            14 => {
                v17 = ((v25.wrapping_add(3_i64)) as i128);
                v16 = ((v25.wrapping_add(1_i64)) as i128);
                v22 = ((v25.wrapping_add(5_i64)) as i128);
                let _ = sub_ea9a89(&[(0_i64.wrapping_add(17_i64))]);
                _pc = if (v10 == -1_i64) { 15 } else { 16 };
            }
            15 => {
                v12 = (_mm_load_si128(&[(v16 as i64)]) as i128);
                let _ = ((v24.wrapping_add(3_i64)), (v17 as i64));
                let _ = ((v24.wrapping_add(1_i64)), (v12 as i64));
                let _ = ((v24.wrapping_add(0_i64)), -1_i64);
                _pc = 23;
            }
            16 => {
                let _ = ((v26.wrapping_add(5_i64)), (v22 as i64));
                let _ = ((v26.wrapping_add(1_i64)), _mm_load_si128(&[(v16 as i64)]));
                let _ = ((v26.wrapping_add(3_i64)), (v17 as i64));
                let _ = ((v26.wrapping_add(0_i64)), v10);
                let _ = sub_b4f3e0(&[0_i64]);
                _pc = if ((v27 as i64) == 1_i64) { 17 } else { 18 };
            }
            17 => {
                v11 = (_mm_loadu_si128(&[v28]) as i128);
                let _ = ((v24.wrapping_add(3_i64)), (v28.wrapping_add(1_i64)));
                let _ = ((v24.wrapping_add(1_i64)), (v11 as i64));
                let _ = ((v24.wrapping_add(0_i64)), -1_i64);
                _pc = 22;
            }
            18 => {
                let _ = sub_ed8370(&[0_i64, 0_i64]);
                let _ = sub_cd6a26(&[0_i64]);
                _pc = if ((v25.wrapping_add(0_i64)) == -1_i64) { 19 } else { 20 };
            }
            19 => {
                v23 = (v25.wrapping_add(1_i64));
                let _ = sub_eaccbd(&[(0_i64.wrapping_add(2_i64)), 0_i64]);
                let _ = sub_cd7b0d(&[0_i64]);
                let _ = ((v24.wrapping_add(1_i64)), 2_i64);
                let _ = ((v24.wrapping_add(0_i64)), -1_i64);
                _pc = 21;
            }
            20 => {
                let _ = qmemcpy(&[v24, v25, 0_i64]);
                _pc = 21;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                let _ = sub_cd2e37(&[0_i64]);
                _pc = 23;
            }
            23 => {
                let _ = qmemcpy(&[a1, v24, 144_i64]);
                v13 = ((if (a1 == -2_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
                let _ = (v15, 1_i64);
                _pc = if (!((v13 as i64) != 0_i64)) { 24 } else { 26 };
            }
            24 => {
                let _ = sub_ebead3(&[0_i64]);
                let _ = sub_3f795d(&[(0_i64.wrapping_add(5_i64)), (0_i64.wrapping_add(6_i64))]);
                result = (1_i64 as i8);
                _pc = 28;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                let _ = (a1, -2_i64);
                result = (3_i64 as i8);
                _pc = 28;
            }
            28 => {
                let _ = ((a2.wrapping_add(2192_i64)), (result as i64));
                return ((result as i64) as i8);
            }
            29 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i8
}
