// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-platform/src/collate.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=366 | chunks=10
#[allow(dead_code)]
struct Locals139D8D0 {
    a1: i64,
    a2: i64,
    a3: u64,
    a4: i32,
    i: i64,
    n: u64,
    ptr: i64,
    ptra: i64,
    s1: i64,
    s2: i64,
    si128: i128,
    src: i64,
    srca: i64,
    srcb: i64,
    v10: i128,
    v100: i64,
    v101: i64,
    v102: i32,
    v103: bool,
    v104: i64,
    v105: u64,
    v106: i64,
    v107: i32,
    v108: i64,
    v109: i64,
    v11: i128,
    v110: i64,
    v111: i64,
    v112: u64,
    v113: i64,
    v114: i64,
    v115: i64,
    v116: u64,
    v117: u64,
    v118: i64,
    v119: i64,
    v12: i128,
    v120: u64,
    v121: i64,
    v122: f64,
    v123: i32,
    v124: i64,
    v125: bool,
    v13: u64,
    v132: i8,
    v133: i64,
    v134: i64,
    v136: i128,
    v137: i64,
    v138: i64,
    v139: u64,
    v14: i64,
    v141: i64,
    v142: i64,
    v144: i64,
    v145: i64,
    v146: i128,
    v147: i128,
    v148: u64,
    v149: u64,
    v15: u64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i64,
    v16: u64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: u64,
    v164: i64,
    v165: i64,
    v166: u64,
    v167: i64,
    v168: i64,
    v169: u64,
    v17: i64,
    v18: i64,
    v19: i128,
    v20: i128,
    v21: i128,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: u64,
    v26: u64,
    v28: i64,
    v29: u32,
    v30: i64,
    v31: i64,
    v32: u64,
    v33: u32,
    v34: i64,
    v35: i64,
    v36: i32,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: i32,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: i64,
    v46: i128,
    v47: i128,
    v48: i128,
    v49: i128,
    v5: u64,
    v50: i128,
    v51: i64,
    v52: i128,
    v53: i128,
    v54: i128,
    v55: i128,
    v56: i8,
    v57: i64,
    v58: i64,
    v59: i8,
    v61: i64,
    v62: i64,
    v63: i64,
    v64: bool,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: u64,
    v69: u64,
    v7: i64,
    v70: i64,
    v71: u64,
    v72: i64,
    v73: u8,
    v74: bool,
    v75: bool,
    v76: u32,
    v77: i8,
    v78: u64,
    v79: u64,
    v8: i128,
    v80: u64,
    v81: u64,
    v82: u64,
    v83: i64,
    v84: i64,
    v86: bool,
    v87: bool,
    v88: i64,
    v89: u64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i64,
    v93: i64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u32,
    _ret: i64,
}

// split-helper 1/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part0(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133ebb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_133f400 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1e472d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (__int64(&[0_i64]), [0_i64]); 0_i64 });
            let _ = ({ let _ = (void(&[0_i64]), [0_i64]); 0_i64 });
            l.v4 = ((l.a4 as i64) as i32);
            l.v5 = ((l.a3 as i64) as u64);
            return Some(if ((l.a4 as i64) <= 0_i64) { 1 } else { 11 });
        }
        1 => {
            l.v161 = (((((l.v161 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            let _ = sub_133f400(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.a3 as i64).wrapping_add(448_i64))]); 0_i64 })]);
            return Some(if ((l.v136 as i64) == 255_i64) { 2 } else { 4 });
        }
        2 => {
            l.v7 = ((l.v136 as i64).wrapping_add(1_i64));
            l.v8 = (l.v137 as i128);
            return Some(28);
        }
        3 => {
            return Some(4);
        }
        4 => {
            return Some(5);
        }
        5 => {
            l.v9 = malloc(&[0_i64]);
            return Some(if (l.v9 != 0_i64) { 6 } else { 9 });
        }
        6 => {
            let _ = (l.v9, 1_i64);
            let _ = ((l.v9.wrapping_add(1_i64)), 1_i64);
            l.v10 = (_mm_loadu_si128(&[l.v137]) as i128);
            l.v11 = (_mm_loadu_si128(&[(l.v137.wrapping_add(16_i64))]) as i128);
            l.v12 = (_mm_loadu_si128(&[(l.v138.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v9.wrapping_add(1_i64)), (l.v136 as i64));
            let _ = ((l.v9.wrapping_add(2_i64)), (l.v10 as i64));
            let _ = ((l.v9.wrapping_add(3_i64)), (l.v11 as i64));
            let _ = ((l.v9.wrapping_add(4_i64)), (l.v12 as i64));
            let _ = ((l.v9.wrapping_add(10_i64)), (l.v139 as i64));
            l.v13 = ((((((((((l.v136 as i64) as u64) >> 56) as u8) as i64).wrapping_shl((16_i64 as u32))) | ((l.v136 as i64).wrapping_add(5_i64))).wrapping_shl((32_i64 as u32))) | ((l.v136 as i64).wrapping_add(1_i64))) as u64);
            l.v14 = (l.v137.wrapping_add(16_i64));
            l.v15 = ((l.v138.wrapping_add(2_i64)) as u64);
            l.v16 = ((l.v139 as i64) as u64);
            l.v17 = 1_i64;
            return Some(7);
        }
        7 => {
            let _ = (l.a1, (((l.v13 as i64).wrapping_shl((8_i64 as u32))) | 9_i64));
            let _ = ((l.a1.wrapping_add(8_i64)), l.v17);
            let _ = ((l.a1.wrapping_add(16_i64)), l.v9);
            let _ = ((l.a1.wrapping_add(24_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(32_i64)), l.v14);
            let _ = ((l.a1.wrapping_add(40_i64)), 0_i64);
            let _ = ((l.a1.wrapping_add(48_i64)), -1_i64);
            let _ = ((l.a1.wrapping_add(56_i64)), (l.v15 as i64));
            let _ = ((l.a1.wrapping_add(64_i64)), (l.v16 as i64));
            l._ret = l.a1;
            return None;
        }
        8 => {
            return Some(9);
        }
        9 => {
            return Some(26);
        }
        10 => {
            return Some(11);
        }
        11 => {
            let _ = sub_133ebb0(&[0_i64, 0_i64, (l.a3 as i64)]);
            return Some(if ((l.v136 as i64) != 255_i64) { 12 } else { 14 });
        }
        12 => {
            return Some(5);
        }
        13 => {
            return Some(14);
        }
        14 => {
            l.v7 = ((l.v136 as i64).wrapping_add(1_i64));
            l.v8 = (l.v137 as i128);
            return Some(if ((l.v4 as i64) != 1_i64) { 15 } else { 27 });
        }
        15 => {
            let _ = sub_133ebb0(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(1_i64.wrapping_sub((l.v4 as i64)))]); 0_i64 }), 0_i64]);
            return Some(if ((l.v136 as i64) == 255_i64) { 16 } else { 18 });
        }
        16 => {
            l.v4 = ((l.v4 as i64).wrapping_sub(2_i64) as i32);
            return Some(32);
        }
        17 => {
            return Some(18);
        }
        18 => {
            return Some(19);
        }
        19 => {
            l.v9 = malloc(&[0_i64]);
            return Some(if (l.v9 != 0_i64) { 20 } else { 25 });
        }
        20 => {
            l.ptr = (l.v8 as i64);
            l.v18 = l.v7;
            let _ = (l.v9, 1_i64);
            let _ = ((l.v9.wrapping_add(1_i64)), 1_i64);
            l.v19 = (_mm_loadu_si128(&[l.v137]) as i128);
            l.v20 = (_mm_loadu_si128(&[(l.v137.wrapping_add(16_i64))]) as i128);
            l.v21 = (_mm_loadu_si128(&[(l.v138.wrapping_add(1_i64))]) as i128);
            let _ = ((l.v9.wrapping_add(1_i64)), (l.v136 as i64));
            let _ = ((l.v9.wrapping_add(2_i64)), (l.v19 as i64));
            let _ = ((l.v9.wrapping_add(3_i64)), (l.v20 as i64));
            let _ = ((l.v9.wrapping_add(4_i64)), (l.v21 as i64));
            let _ = ((l.v9.wrapping_add(10_i64)), (l.v139 as i64));
            l.v13 = ((((((((((l.v136 as i64) as u64) >> 56) as u8) as i64).wrapping_shl((16_i64 as u32))) | ((l.v136 as i64).wrapping_add(5_i64))).wrapping_shl((32_i64 as u32))) | ((l.v136 as i64).wrapping_add(1_i64))) as u64);
            l.v14 = (l.v137.wrapping_add(16_i64));
            l.v15 = ((l.v138.wrapping_add(2_i64)) as u64);
            l.v16 = ((l.v139 as i64) as u64);
            l.v17 = 2_i64;
            return Some(21);
        }
        21 => {
            return Some(if (l.v18 != 0_i64) { 22 } else { 23 });
        }
        22 => {
            l.v22 = l.ptr;
            l.v23 = l.a1;
            l.v24 = l.v9;
            l.ptra = l.v14;
            l.v25 = ((l.v16 as i64) as u64);
            l.v26 = ((l.v15 as i64) as u64);
            let _ = free(&[0_i64]);
            l.v15 = ((l.v26 as i64) as u64);
            l.v16 = ((l.v25 as i64) as u64);
            l.v14 = l.ptra;
            l.v9 = l.v24;
            l.a1 = l.v23;
            return Some(23);
        }
        23 => {
            return Some(7);
        }
        24 => {
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(27);
        }
        27 => {
            l.v4 = (0_i64 as i32);
            return Some(28);
        }
        28 => {
            l.v161 = (((((l.v161 as i64) >> 8) << 8) | ((0_i64 as u8) as i64)));
            let _ = sub_133f400(&[0_i64, 0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v5 as i64).wrapping_add(448_i64))]); 0_i64 })]);
            return Some(if ((l.v136 as i64) != 255_i64) { 29 } else { 31 });
        }
        29 => {
            return Some(19);
        }
        30 => {
            return Some(31);
        }
        31 => {
            return Some(32);
        }
        32 => {
            l.v28 = ((l.v136 as i64).wrapping_add(1_i64));
            let _ = ((l.v146 as i64), (l.v137.wrapping_add(8_i64)));
            l.s2 = l.v137;
            l.ptr = (l.v8 as i64);
            l.v150 = ((l.v136 as i64).wrapping_add(1_i64));
            return Some(if ((l.v4 as i64) != 0_i64) { 33 } else { 45 });
        }
        33 => {
            l.v29 = (((l.v4 as i64).wrapping_neg()) as u32);
            l.v30 = sub_1e472d0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v5 as i64).wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
            return Some(if (l.v30 != 0_i64) { 34 } else { 43 });
        }
        34 => {
            let _ = sub_133ebb0(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v136 as i64) != 255_i64) { 35 } else { 42 });
        }
        35 => {
            l.v132 = ((l.v136 as i64) as i8);
            l.v18 = l.v7;
            l.v146 = (l.v138 as i128);
            l.n = ((l.v138.wrapping_add(2_i64)) as u64);
            l.v16 = ((l.v139 as i64) as u64);
            l.v123 = ((((((l.v136 as i64) as u64) >> 56) as u8) as i64) as i32);
            l.v33 = (((l.v136 as i64).wrapping_add(5_i64)) as u32);
            l.v34 = ((l.v136 as i64).wrapping_add(1_i64));
            l.src = ((l.v136 as i64).wrapping_add(1_i64));
            l.v145 = l.v137;
            l.v14 = (l.v137.wrapping_add(16_i64));
            l.v147 = ((l.v137.wrapping_add(8_i64)) as i128);
            l.v9 = malloc(&[0_i64]);
            return Some(if (l.v9 != 0_i64) { 36 } else { 40 });
        }
        36 => {
            l.v13 = ((((((l.v123 as i64).wrapping_shl((16_i64 as u32))) | (l.v33 as i64)).wrapping_shl((32_i64 as u32))) | l.v34) as u64);
            let _ = (l.v9, 1_i64);
            let _ = ((l.v9.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v9.wrapping_add(16_i64)), (l.v132 as i64));
            let _ = ((l.v9.wrapping_add(17_i64)), (l.v13 as i64));
            let _ = ((l.v9.wrapping_add(23_i64)), (((((l.v13 as i64) as u64) >> 48) as u8) as i64));
            let _ = ((l.v9.wrapping_add(21_i64)), (((((l.v13 as i64) as u64) >> 32) as u16) as i64));
            let _ = ((l.v9.wrapping_add(3_i64)), l.src);
            let _ = ((l.v9.wrapping_add(4_i64)), l.v145);
            let _ = ((l.v9.wrapping_add(40_i64)), (l.v147 as i64));
            let _ = ((l.v9.wrapping_add(56_i64)), (l.v146 as i64));
            l.v15 = ((l.n as i64) as u64);
            let _ = ((l.v9.wrapping_add(9_i64)), (l.n as i64));
            let _ = ((l.v9.wrapping_add(10_i64)), (l.v16 as i64));
            l.v17 = 3_i64;
            return Some(if (l.v150 != 0_i64) { 37 } else { 38 });
        }
        37 => {
            let _ = ((l.v146 as i64), l.v9);
            let _ = free(&[0_i64]);
            l.v15 = ((l.n as i64) as u64);
            l.v9 = (l.v146 as i64);
            return Some(38);
        }
        38 => {
            return Some(21);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part1(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_and_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_andnot_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadl_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_or_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let bcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_e78350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(26);
        }
        41 => {
            return Some(42);
        }
        42 => {
            let _ = ((l.v147 as i64), (l.v5 as i64));
            l.v35 = ((l.v136 as i64).wrapping_add(1_i64));
            l.v5 = ((l.v137.wrapping_add(8_i64)) as u64);
            l.v30 = l.v137;
            return Some(44);
        }
        43 => {
            let _ = ((l.v147 as i64), (l.v5 as i64));
            l.v35 = -1_i64;
            return Some(44);
        }
        44 => {
            l.v145 = l.v7;
            return Some(46);
        }
        45 => {
            let _ = ((l.v147 as i64), (l.v5 as i64));
            l.v145 = l.v7;
            l.v136 = ((((((l.v136 as i64) >> 8) << 8) | ((0_i64 as u8) as i64))) as i128);
            l.v30 = sub_e78350(&[0_i64]);
            l.v35 = -1_i64;
            return Some(46);
        }
        46 => {
            l.v36 = (0_i64 as i32);
            l.v37 = 0_i64;
            l.v160 = l.v30;
            return Some(if (l.v35 != -1_i64) { 47 } else { 48 });
        }
        47 => {
            l.v37 = l.v30;
            return Some(48);
        }
        48 => {
            l.v38 = ((l.v8 as i64).wrapping_add(1_i64));
            return Some(if ((((l.v8 as i64).wrapping_add(1_i64)) == (l.v146 as i64)) && (bcmp(&[0_i64, l.s2, ({ let _ = (0_i64, [((l.v8 as i64).wrapping_add(1_i64))]); 0_i64 })]) == 0_i64)) { 49 } else { 51 });
        }
        49 => {
            return Some(358);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if (l.v37 == 0_i64) { 52 } else { 53 });
        }
        52 => {
            l.v5 = (5_i64 as u64);
            return Some(53);
        }
        53 => {
            l.v39 = 0_i64;
            return Some(if (l.v37 != 0_i64) { 54 } else { 55 });
        }
        54 => {
            l.v39 = l.v37;
            return Some(55);
        }
        55 => {
            return Some(if (((l.v5 as i64) & -9223372036854775808_i64) != 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(113);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(if ((l.v5 as i64) != 0_i64) { 59 } else { 88 });
        }
        59 => {
            l.v40 = malloc(&[0_i64]);
            return Some(if (l.v40 == 0_i64) { 60 } else { 62 });
        }
        60 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(160);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v41 = l.v40;
            return Some(if ((l.v5 as i64) < 8_i64) { 63 } else { 65 });
        }
        63 => {
            l.v42 = 0_i64;
            return Some(82);
        }
        64 => {
            return Some(65);
        }
        65 => {
            return Some(if ((l.v5 as i64) >= 32_i64) { 66 } else { 75 });
        }
        66 => {
            l.v42 = ((l.v5 as i64) & 9223372036854775776_i64);
            l.v44 = 0_i64;
            l.si128 = (_mm_load_si128(&[0_i64]) as i128);
            l.v46 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(67);
        }
        67 => {
            l.v47 = (_mm_loadu_si128(&[(l.v39.wrapping_add(l.v44))]) as i128);
            l.v48 = (_mm_loadu_si128(&[(l.v39.wrapping_add((l.v44.wrapping_add(16_i64))))]) as i128);
            l.v49 = (_mm_cmpeq_epi8(&[(l.v47 as i64), (l.si128 as i64)]) as i128);
            l.v50 = (_mm_cmpeq_epi8(&[(l.v48 as i64), (l.si128 as i64)]) as i128);
            let _ = ((l.v41.wrapping_add(l.v44)), _mm_or_si128(&[_mm_and_si128(&[(l.v49 as i64), (l.v46 as i64)]), _mm_andnot_si128(&[(l.v49 as i64), (l.v47 as i64)])]));
            let _ = ((l.v41.wrapping_add((l.v44.wrapping_add(16_i64)))), _mm_or_si128(&[_mm_and_si128(&[(l.v50 as i64), (l.v46 as i64)]), _mm_andnot_si128(&[(l.v50 as i64), (l.v48 as i64)])]));
            l.v44 = (l.v44 as i64).wrapping_add(32_i64);
            return Some(if (l.v42 != l.v44) { 67 } else { 68 });
        }
        68 => {
            return Some(if ((l.v5 as i64) == l.v42) { 69 } else { 71 });
        }
        69 => {
            return Some(86);
        }
        70 => {
            return Some(71);
        }
        71 => {
            return Some(if (((l.v5 as i64) & 24_i64) == 0_i64) { 72 } else { 74 });
        }
        72 => {
            return Some(82);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(76);
        }
        75 => {
            l.v42 = 0_i64;
            return Some(76);
        }
        76 => {
            l.v51 = l.v42;
            l.v42 = ((l.v5 as i64) & 9223372036854775800_i64);
            l.v52 = (_mm_load_si128(&[0_i64]) as i128);
            l.v53 = (_mm_load_si128(&[0_i64]) as i128);
            return Some(77);
        }
        77 => {
            l.v54 = (_mm_loadl_epi64(&[(l.v39.wrapping_add(l.v51))]) as i128);
            l.v55 = (_mm_cmpeq_epi8(&[(l.v54 as i64), (l.v52 as i64)]) as i128);
            let _ = ((l.v41.wrapping_add(l.v51)), (_mm_or_si128(&[_mm_and_si128(&[(l.v55 as i64), (l.v53 as i64)]), _mm_andnot_si128(&[(l.v55 as i64), (l.v54 as i64)])]).wrapping_add(0_i64)));
            l.v51 = (l.v51 as i64).wrapping_add(8_i64);
            return Some(if (l.v42 != l.v51) { 77 } else { 78 });
        }
        78 => {
            return Some(79);
        }
        79 => {
            return Some(if ((l.v5 as i64) != l.v42) { 80 } else { 85 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part2(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_30bae0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(82);
        }
        81 => {
            let _ = ((l.v41.wrapping_add(0_i64)), (l.v56 as i64));
            return Some(79);
        }
        82 => {
            l.v56 = ((l.v39.wrapping_add(l.v42)) as i8);
            return Some(if ((l.v56 as i64) == 95_i64) { 83 } else { 84 });
        }
        83 => {
            l.v56 = (45_i64 as i8);
            return Some(84);
        }
        84 => {
            return Some(79);
        }
        85 => {
            return Some(86);
        }
        86 => {
            let _ = sub_30bae0(&[0_i64, 0_i64, 0_i64]);
            let _ = free(&[0_i64]);
            l.v43 = ((l.v136 as i64).wrapping_add(1_i64));
            l.v31 = l.v137;
            return Some(89);
        }
        87 => {
            return Some(88);
        }
        88 => {
            let _ = ((l.v136 as i64), 0_i64);
            l.v43 = 1_i64;
            l.v31 = 0_i64;
            return Some(89);
        }
        89 => {
            l.s1 = (l.v43.wrapping_add(8_i64));
            l.v124 = 0_i64;
            l.v57 = 0_i64;
            l.v159 = l.v35;
            l.v133 = l.v31;
            return Some(90);
        }
        90 => {
            return Some(if true { 91 } else { 121 });
        }
        91 => {
            l.v38 = (l.v31.wrapping_sub(l.v57));
            l.v58 = (l.v57.wrapping_add(l.v43));
            return Some(if ((l.v31.wrapping_sub(l.v57)) > 15_i64) { 92 } else { 94 });
        }
        92 => {
            return Some(121);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v59 = (1_i64 as i8);
            return Some(if (l.v31 == l.v57) { 95 } else { 101 });
        }
        95 => {
            return Some(96);
        }
        96 => {
            l.v63 = l.v31;
            l.v28 = l.v31;
            l.v64 = ((if (l.v31 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v31 >= 0_i64) { 97 } else { 99 });
        }
        97 => {
            return Some(154);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(113);
        }
        100 => {
            return Some(101);
        }
        101 => {
            l.i = 0_i64;
            return Some(102);
        }
        102 => {
            return Some(if ((l.v58.wrapping_add(l.i)) != 45_i64) { 103 } else { 107 });
        }
        103 => {
            return Some(if (l.v38 == 0_i64) { 104 } else { 106 });
        }
        104 => {
            return Some(96);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(102);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v63 = (l.v57.wrapping_add((l.i.wrapping_add(1_i64))));
            l.v28 = (l.v57.wrapping_add(l.i));
            return Some(if ((l.v28 < l.v31) && ((l.v43.wrapping_add(l.v28)) == 45_i64)) { 109 } else { 114 });
        }
        109 => {
            l.v59 = (0_i64 as i8);
            l.v124 = l.v63;
            l.v64 = ((if (l.v28 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v28 >= 0_i64) { 110 } else { 112 });
        }
        110 => {
            return Some(154);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(113);
        }
        113 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(114);
        }
        114 => {
            l.v57 = l.v63;
            return Some(if (l.v63 > l.v31) { 115 } else { 120 });
        }
        115 => {
            l.v59 = (1_i64 as i8);
            l.v28 = l.v31;
            l.v64 = ((if (l.v31 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v31 >= 0_i64) { 116 } else { 118 });
        }
        116 => {
            return Some(154);
        }
        117 => {
            return Some(118);
        }
        118 => {
            return Some(113);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part3(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(90);
        }
        121 => {
            l.v32 = ((((l.v58.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v58)) as u64);
            return Some(if ((l.v32 as i64) == 0_i64) { 122 } else { 130 });
        }
        122 => {
            l.v31 = (l.v38.wrapping_sub(16_i64));
            l.v32 = (0_i64 as u64);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if (((((l.v57.wrapping_add((l.v43.wrapping_add((8_i64.wrapping_add((l.v32 as i64))))))) ^ 3255307777713450285_i64) | (72340172838076672_i64.wrapping_sub(((l.v57.wrapping_add((l.v43.wrapping_add((8_i64.wrapping_add((l.v32 as i64))))))) ^ 3255307777713450285_i64)))) & (((l.v57.wrapping_add((l.v43.wrapping_add((l.v32 as i64))))) | (72340172838076672_i64.wrapping_sub(((l.v57.wrapping_add((l.v43.wrapping_add((l.v32 as i64))))) ^ 3255307777713450285_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 125 } else { 127 });
        }
        125 => {
            return Some(128);
        }
        126 => {
            return Some(127);
        }
        127 => {
            l.v32 = ((l.v32 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v32 as i64) <= l.v31) { 123 } else { 128 });
        }
        128 => {
            return Some(141);
        }
        129 => {
            return Some(130);
        }
        130 => {
            l.i = 0_i64;
            return Some(131);
        }
        131 => {
            return Some(if (l.i != (l.v32 as i64)) { 132 } else { 137 });
        }
        132 => {
            return Some(if ((l.v58.wrapping_add(l.i)) == 45_i64) { 134 } else { 136 });
        }
        133 => {
            l.i = (l.i as i64).wrapping_add(1_i64) as i64;
            return Some(131);
        }
        134 => {
            return Some(108);
        }
        135 => {
            return Some(136);
        }
        136 => {
            return Some(131);
        }
        137 => {
            l.v31 = (l.v38.wrapping_sub(16_i64));
            return Some(if ((l.v32 as i64) <= (l.v38.wrapping_sub(16_i64))) { 138 } else { 140 });
        }
        138 => {
            return Some(124);
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(141);
        }
        141 => {
            l.v59 = (1_i64 as i8);
            return Some(if (l.v38 != (l.v32 as i64)) { 142 } else { 150 });
        }
        142 => {
            l.v61 = (l.v58.wrapping_add((l.v32 as i64)));
            l.v31 = l.v133;
            l.v38 = ((l.v133.wrapping_add(((l.v32 as i64).wrapping_neg()))).wrapping_sub(l.v57));
            l.v62 = 0_i64;
            return Some(143);
        }
        143 => {
            return Some(if ((l.v61.wrapping_add(l.v62)) != 45_i64) { 144 } else { 148 });
        }
        144 => {
            return Some(if (l.v38 == 0_i64) { 145 } else { 147 });
        }
        145 => {
            return Some(96);
        }
        146 => {
            return Some(147);
        }
        147 => {
            return Some(143);
        }
        148 => {
            l.i = ((l.v32 as i64).wrapping_add(l.v62));
            return Some(108);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v28 = l.v133;
            l.v63 = l.v133;
            l.v64 = ((if (l.v133 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (l.v133 < 0_i64) { 151 } else { 153 });
        }
        151 => {
            return Some(113);
        }
        152 => {
            return Some(153);
        }
        153 => {
            return Some(154);
        }
        154 => {
            l.srca = l.v43;
            return Some(if ((l.v64 as i64) != 0_i64) { 155 } else { 158 });
        }
        155 => {
            l.v144 = (0_i64.wrapping_add(1_i64));
            l.v28 = 0_i64;
            return Some(156);
        }
        156 => {
            l.v125 = (0_i64 != 0_i64);
            return Some(241);
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v142 = l.v63;
            l.v65 = malloc(&[0_i64]);
            return Some(if (l.v65 == 0_i64) { 159 } else { 161 });
        }
        159 => {
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part4(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172823 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v122 = (sub_16c973(&[0_i64, 0_i64]) as f64);
            let _ = sub_172823(&[0_i64]);
            return Some(161);
        }
        161 => {
            l.v66 = l.v65;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v144 = l.v66;
            return Some(if (l.v28 != 2_i64) { 162 } else { 164 });
        }
        162 => {
            return Some(156);
        }
        163 => {
            return Some(164);
        }
        164 => {
            l.v28 = 2_i64;
            return Some(if (((if (l.v66 != 29286_i64) { 1_i64 } else { 0_i64 }) | (l.v59 as i64)) != 0_i64) { 165 } else { 167 });
        }
        165 => {
            return Some(156);
        }
        166 => {
            return Some(167);
        }
        167 => {
            l.v67 = l.v133;
            l.v68 = (l.v142 as u64);
            return Some(if (l.v133 < l.v142) { 168 } else { 173 });
        }
        168 => {
            l.v69 = (l.v124 as u64);
            return Some(if ((l.v133.wrapping_sub(l.v124)) == 2_i64) { 169 } else { 171 });
        }
        169 => {
            return Some(240);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(156);
        }
        172 => {
            return Some(173);
        }
        173 => {
            l.v69 = (l.v124 as u64);
            return Some(174);
        }
        174 => {
            l.v112 = ((l.v69 as i64) as u64);
            return Some(175);
        }
        175 => {
            return Some(if (2_i64 != 0_i64) { 176 } else { 236 });
        }
        176 => {
            l.v113 = (l.v67.wrapping_add(((l.v68 as i64).wrapping_neg())));
            l.v114 = ((l.v68 as i64).wrapping_add(l.srca));
            return Some(if ((l.v67.wrapping_add(((l.v68 as i64).wrapping_neg()))) <= 15_i64) { 177 } else { 193 });
        }
        177 => {
            return Some(if (l.v67 != (l.v68 as i64)) { 178 } else { 186 });
        }
        178 => {
            l.v115 = 0_i64;
            return Some(179);
        }
        179 => {
            return Some(if ((l.v114.wrapping_add(l.v115)) != 45_i64) { 180 } else { 184 });
        }
        180 => {
            return Some(if (l.v113 == 0_i64) { 181 } else { 183 });
        }
        181 => {
            return Some(187);
        }
        182 => {
            return Some(183);
        }
        183 => {
            return Some(179);
        }
        184 => {
            return Some(220);
        }
        185 => {
            return Some(186);
        }
        186 => {
            return Some(187);
        }
        187 => {
            l.v69 = ((l.v112 as i64) as u64);
            return Some(188);
        }
        188 => {
            return Some(if ((l.v67.wrapping_add(((l.v69 as i64).wrapping_neg()))) != (0_i64.wrapping_add(2_i64))) { 189 } else { 191 });
        }
        189 => {
            return Some(156);
        }
        190 => {
            return Some(191);
        }
        191 => {
            return Some(240);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v116 = ((((l.v114.wrapping_add(7_i64)) & -8_i64).wrapping_sub(l.v114)) as u64);
            return Some(if ((l.v116 as i64) != 0_i64) { 194 } else { 205 });
        }
        194 => {
            l.v115 = 0_i64;
            return Some(195);
        }
        195 => {
            return Some(if ((l.v114.wrapping_add(l.v115)) != 45_i64) { 196 } else { 203 });
        }
        196 => {
            return Some(if ((l.v116 as i64) == 0_i64) { 197 } else { 202 });
        }
        197 => {
            l.v117 = ((l.v113.wrapping_sub(16_i64)) as u64);
            return Some(if ((l.v116 as i64) <= (l.v113.wrapping_sub(16_i64))) { 198 } else { 200 });
        }
        198 => {
            return Some(207);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part5(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    match pc {
        200 => {
            return Some(212);
        }
        201 => {
            return Some(202);
        }
        202 => {
            return Some(195);
        }
        203 => {
            return Some(220);
        }
        204 => {
            return Some(205);
        }
        205 => {
            l.v117 = ((l.v113.wrapping_sub(16_i64)) as u64);
            l.v116 = (0_i64 as u64);
            return Some(206);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(if (((((l.s1.wrapping_add(((l.v68 as i64).wrapping_add((l.v116 as i64))))) ^ 3255307777713450285_i64) | (72340172838076672_i64.wrapping_sub(((l.s1.wrapping_add(((l.v68 as i64).wrapping_add((l.v116 as i64))))) ^ 3255307777713450285_i64)))) & (((l.s1.wrapping_add(((l.v68 as i64).wrapping_add(((l.v116 as i64).wrapping_sub(8_i64)))))) | (72340172838076672_i64.wrapping_sub(((l.s1.wrapping_add(((l.v68 as i64).wrapping_add(((l.v116 as i64).wrapping_sub(8_i64)))))) ^ 3255307777713450285_i64)))) & -9187201950435737472_i64)) != -9187201950435737472_i64) { 208 } else { 210 });
        }
        208 => {
            return Some(211);
        }
        209 => {
            return Some(210);
        }
        210 => {
            l.v116 = ((l.v116 as i64).wrapping_add(16_i64) as u64);
            return Some(if ((l.v116 as i64) <= (l.v117 as i64)) { 206 } else { 211 });
        }
        211 => {
            return Some(212);
        }
        212 => {
            return Some(if (l.v113 != (l.v116 as i64)) { 213 } else { 234 });
        }
        213 => {
            l.v118 = (l.v114.wrapping_add((l.v116 as i64)));
            l.v67 = l.v133;
            l.v119 = 0_i64;
            return Some(214);
        }
        214 => {
            return Some(if ((l.v118.wrapping_add(l.v119)) != 45_i64) { 215 } else { 219 });
        }
        215 => {
            return Some(if ((l.v133.wrapping_add((((l.v116 as i64).wrapping_neg()).wrapping_sub((l.v68 as i64))))) == 0_i64) { 216 } else { 218 });
        }
        216 => {
            return Some(187);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(214);
        }
        219 => {
            l.v115 = ((l.v116 as i64).wrapping_add(l.v119));
            return Some(220);
        }
        220 => {
            l.v120 = ((l.v115.wrapping_add(((l.v68 as i64).wrapping_add(1_i64)))) as u64);
            l.v121 = ((l.v68 as i64).wrapping_add(l.v115));
            return Some(if ((l.v121 >= l.v67) || ((l.v121.wrapping_add(l.srca)) != 45_i64)) { 221 } else { 226 });
        }
        221 => {
            l.v68 = ((l.v120 as i64) as u64);
            return Some(if ((l.v120 as i64) > l.v67) { 222 } else { 224 });
        }
        222 => {
            return Some(187);
        }
        223 => {
            return Some(224);
        }
        224 => {
            return Some(175);
        }
        225 => {
            return Some(226);
        }
        226 => {
            return Some(if (((l.v121.wrapping_add(((l.v112 as i64).wrapping_neg()))) == (0_i64.wrapping_add(2_i64))) && ((l.srca.wrapping_add((l.v112 as i64))) == 24931_i64)) { 227 } else { 229 });
        }
        227 => {
            l.v125 = (1_i64 != 0_i64);
            return Some(241);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v69 = ((l.v120 as i64) as u64);
            l.v68 = ((l.v120 as i64) as u64);
            l.v67 = l.v133;
            return Some(if ((l.v120 as i64) <= l.v133) { 230 } else { 232 });
        }
        230 => {
            return Some(174);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(188);
        }
        233 => {
            return Some(234);
        }
        234 => {
            return Some(236);
        }
        235 => {
            return Some(175);
        }
        236 => {
            l.v69 = ((l.v112 as i64) as u64);
            return Some(if ((l.v133.wrapping_add(((l.v112 as i64).wrapping_neg()))) != (0_i64.wrapping_add(2_i64))) { 237 } else { 239 });
        }
        237 => {
            return Some(156);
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

// split-helper 7/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part6(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_b6b1d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v125 = ((if ((l.srca.wrapping_add((l.v69 as i64))) == 24931_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(241);
        }
        241 => {
            return Some(if ((l.v136 as i64) != 0_i64) { 242 } else { 243 });
        }
        242 => {
            let _ = free(&[0_i64]);
            return Some(243);
        }
        243 => {
            l.v70 = l.v144;
            let _ = sub_b6b1d0(&[0_i64, 0_i64, ({ let _ = (0_i64, [((l.v8 as i64).wrapping_add(1_i64))]); 0_i64 }), 0_i64, 0_i64]);
            let _ = sub_b6b1d0(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v71 = ((l.v163 as i64) as u64);
            return Some(if (l.v137 < (l.v163 as i64)) { 244 } else { 245 });
        }
        244 => {
            l.v71 = (l.v137 as u64);
            return Some(245);
        }
        245 => {
            return Some(if ((l.v71 as i64) != 0_i64) { 246 } else { 258 });
        }
        246 => {
            l.v72 = 0_i64;
            return Some(247);
        }
        247 => {
            return Some(if true { 248 } else { 257 });
        }
        248 => {
            l.v73 = ((((l.v136 as i64).wrapping_add(1_i64)).wrapping_add((8_i64.wrapping_mul(l.v72)))) as u8);
            l.v74 = ((if ((l.v162.wrapping_add((8_i64.wrapping_mul(l.v72)))) < (l.v73 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v75 = ((if ((l.v162.wrapping_add((8_i64.wrapping_mul(l.v72)))) == (l.v73 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v162.wrapping_add((8_i64.wrapping_mul(l.v72)))) == (l.v73 as i64)) { 249 } else { 250 });
        }
        249 => {
            l.v76 = ((((l.v136 as i64).wrapping_add(1_i64)).wrapping_add(((8_i64.wrapping_mul(l.v72)).wrapping_add(4_i64)))) as u32);
            l.v74 = ((if ((l.v162.wrapping_add(((8_i64.wrapping_mul(l.v72)).wrapping_add(4_i64)))) < (l.v76 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v75 = ((if ((l.v162.wrapping_add(((8_i64.wrapping_mul(l.v72)).wrapping_add(4_i64)))) == (l.v76 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(250);
        }
        250 => {
            l.v77 = (((if ((!((l.v74 as i64) != 0_i64)) && (!((l.v75 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }).wrapping_sub((l.v74 as i64))) as i8);
            return Some(if ((l.v77 as i64) != 0_i64) { 251 } else { 253 });
        }
        251 => {
            return Some(257);
        }
        252 => {
            return Some(253);
        }
        253 => {
            return Some(if ((l.v71 as i64) == 0_i64) { 254 } else { 256 });
        }
        254 => {
            return Some(259);
        }
        255 => {
            return Some(256);
        }
        256 => {
            return Some(247);
        }
        257 => {
            return Some(260);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v77 = (((if ((l.v163 as i64) > l.v137) { 1_i64 } else { 0_i64 }).wrapping_sub((if ((l.v163 as i64) < l.v137) { 1_i64 } else { 0_i64 }))) as i8);
            return Some(260);
        }
        260 => {
            l.v151 = ((l.v136 as i64).wrapping_add(1_i64));
            l.v152 = l.v162;
            l.v156 = l.v161;
            l.v157 = l.v164;
            l.v134 = l.v165;
            l.v78 = ((l.v166 as i64) as u64);
            l.v158 = l.v167;
            l.s1 = l.v168;
            l.v79 = ((l.v169 as i64) as u64);
            l.v153 = (l.v136 as i64);
            l.v154 = (l.v137.wrapping_add(8_i64));
            l.v80 = ((l.v138.wrapping_add(0_i64)) as u64);
            l.srcb = (l.v137.wrapping_add(16_i64));
            l.v142 = (l.v138.wrapping_add(2_i64));
            l.v155 = (l.v138.wrapping_add(1_i64));
            l.v81 = ((l.v139 as i64) as u64);
            return Some(if ((l.v77 as i64) != 0_i64) { 261 } else { 267 });
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(if ((l.v77 as i64) == 0_i64) { 263 } else { 265 });
        }
        263 => {
            return Some(319);
        }
        264 => {
            return Some(265);
        }
        265 => {
            return Some(324);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v148 = ((l.v139 as i64) as u64);
            l.v149 = ((l.v169 as i64) as u64);
            l.v82 = ((l.v166 as i64) as u64);
            return Some(if ((l.v138.wrapping_add(0_i64)) < (l.v166 as i64)) { 268 } else { 269 });
        }
        268 => {
            l.v82 = ((l.v138.wrapping_add(0_i64)) as u64);
            return Some(269);
        }
        269 => {
            l.v83 = malloc(&[0_i64]);
            l.v84 = l.v83;
            return Some(if (!((l.v125 as i64) != 0_i64)) { 270 } else { 275 });
        }
        270 => {
            return Some(if (l.v83 != 0_i64) { 271 } else { 273 });
        }
        271 => {
            let _ = (0_i64, 0_i64);
            return Some(279);
        }
        272 => {
            return Some(273);
        }
        273 => {
            return Some(274);
        }
        274 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(275);
        }
        275 => {
            return Some(if (l.v83 == 0_i64) { 276 } else { 278 });
        }
        276 => {
            return Some(274);
        }
        277 => {
            return Some(278);
        }
        278 => {
            let _ = (0_i64, 0_i64);
            return Some(279);
        }
        279 => {
            let _ = (l.v84, 0_i64);
            let _ = ((l.v84.wrapping_add(1_i64)), (l.v82 as i64));
            l.v141 = 0_i64;
            let _ = (0_i64, (0_i64.wrapping_add(3_i64)));
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part7(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172658 = |_a: &[i64]| -> i64 { panic!("index out of bounds") };
    #[allow(non_snake_case)] let v126 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            return Some(if true { 281 } else { 312 });
        }
        281 => {
            l.v88 = l.v84;
            return Some(if (v126(&[0_i64]) != 1_i64) { 282 } else { 284 });
        }
        282 => {
            return Some(312);
        }
        283 => {
            return Some(284);
        }
        284 => {
            return Some(if ((l.v89 as i64) >= (l.v78 as i64)) { 285 } else { 286 });
        }
        285 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(286);
        }
        286 => {
            return Some(if ((l.v89 as i64) >= (l.v80 as i64)) { 287 } else { 288 });
        }
        287 => {
            let _ = sub_172658(&[0_i64, 0_i64, 0_i64]);
            return Some(288);
        }
        288 => {
            l.v90 = (3_i64.wrapping_mul((l.v89 as i64)));
            l.v92 = (l.srcb.wrapping_add(((3_i64.wrapping_mul((l.v89 as i64))).wrapping_add(2_i64))));
            l.v93 = (l.v134.wrapping_add(((3_i64.wrapping_mul((l.v89 as i64))).wrapping_add(2_i64))));
            l.v91 = l.v93;
            return Some(if (l.v92 < l.v93) { 289 } else { 290 });
        }
        289 => {
            l.v93 = l.v92;
            return Some(290);
        }
        290 => {
            return Some(if (l.v93 != 0_i64) { 291 } else { 301 });
        }
        291 => {
            l.v94 = (l.v134.wrapping_add((l.v90.wrapping_add(1_i64))));
            l.v95 = (l.srcb.wrapping_add((l.v90.wrapping_add(1_i64))));
            l.v96 = 0_i64;
            return Some(292);
        }
        292 => {
            return Some(if true { 293 } else { 300 });
        }
        293 => {
            l.v97 = ((l.v95.wrapping_add(l.v96)) as u32);
            l.v86 = ((if ((l.v94.wrapping_add(l.v96)) < (l.v97 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v87 = ((if ((l.v94.wrapping_add(l.v96)) == (l.v97 as i64)) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v94.wrapping_add(l.v96)) != (l.v97 as i64)) { 294 } else { 296 });
        }
        294 => {
            return Some(300);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(if (l.v93 == 0_i64) { 297 } else { 299 });
        }
        297 => {
            return Some(302);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(292);
        }
        300 => {
            return Some(303);
        }
        301 => {
            return Some(302);
        }
        302 => {
            l.v86 = ((if (l.v91 < l.v92) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v87 = ((if (l.v91 == l.v92) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(303);
        }
        303 => {
            l.v77 = (((if ((!((l.v86 as i64) != 0_i64)) && (!((l.v87 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }).wrapping_sub((l.v86 as i64))) as i8);
            l.v84 = l.v88;
            return Some(if ((l.v77 as i64) != 0_i64) { 304 } else { 311 });
        }
        304 => {
            let _ = (0_i64, l.v141);
            return Some(if (l.v141 != 0_i64) { 305 } else { 306 });
        }
        305 => {
            let _ = (0_i64, l.v141);
            l.v84 = l.v88;
            return Some(306);
        }
        306 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 307 } else { 309 });
        }
        307 => {
            return Some(316);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(331);
        }
        310 => {
            return Some(311);
        }
        311 => {
            return Some(280);
        }
        312 => {
            let _ = (0_i64, l.v141);
            return Some(if (l.v141 != 0_i64) { 313 } else { 314 });
        }
        313 => {
            let _ = (0_i64, l.v141);
            return Some(314);
        }
        314 => {
            l.v64 = ((if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v79 = ((l.v149 as i64) as u64);
            l.v81 = ((l.v148 as i64) as u64);
            return Some(if (!((l.v64 as i64) != 0_i64)) { 315 } else { 318 });
        }
        315 => {
            l.v77 = (0_i64 as i8);
            l.v84 = l.v88;
            return Some(316);
        }
        316 => {
            let _ = free(&[0_i64]);
            l.v79 = ((l.v149 as i64) as u64);
            l.v81 = ((l.v148 as i64) as u64);
            return Some(262);
        }
        317 => {
            return Some(318);
        }
        318 => {
            return Some(319);
        }
        319 => {
            l.v100 = l.a1;
            l.v101 = ((l.v79 as i64).wrapping_sub((l.v81 as i64)));
            return Some(if ((l.v79 as i64) < (l.v81 as i64)) { 320 } else { 321 });
        }
        _ => None,
    }
}

// split-helper 9/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part8(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            l.v81 = ((l.v79 as i64) as u64);
            return Some(321);
        }
        321 => {
            l.v102 = (memcmp(&[l.s1, 0_i64, 0_i64]) as i32);
            return Some(if ((l.v102 as i64) != 0_i64) { 322 } else { 323 });
        }
        322 => {
            l.v101 = (l.v102 as i64);
            return Some(323);
        }
        323 => {
            l.v64 = ((if (l.v101 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v103 = ((if (l.v101 < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = l.v100;
            l.v77 = (((if ((!((l.v103 as i64) != 0_i64)) && (!((l.v64 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }).wrapping_sub((l.v103 as i64))) as i8);
            return Some(324);
        }
        324 => {
            return Some(if ((l.v77 as i64) == 0_i64) { 325 } else { 330 });
        }
        325 => {
            l.v104 = l.a1;
            l.v105 = ((l.v146 as i64) as u64);
            l.v106 = (((l.v8 as i64).wrapping_add(1_i64)).wrapping_sub((l.v146 as i64)));
            return Some(if (((l.v8 as i64).wrapping_add(1_i64)) < (l.v146 as i64)) { 326 } else { 327 });
        }
        326 => {
            l.v105 = (((l.v8 as i64).wrapping_add(1_i64)) as u64);
            return Some(327);
        }
        327 => {
            l.v107 = (memcmp(&[0_i64, l.s2, 0_i64]) as i32);
            return Some(if ((l.v107 as i64) != 0_i64) { 328 } else { 329 });
        }
        328 => {
            l.v106 = (l.v107 as i64);
            return Some(329);
        }
        329 => {
            l.v64 = ((if (l.v106 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v103 = ((if (l.v106 < 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.a1 = l.v104;
            l.v77 = (((if ((!((l.v103 as i64) != 0_i64)) && (!((l.v64 as i64) != 0_i64))) { 1_i64 } else { 0_i64 }).wrapping_sub((l.v103 as i64))) as i8);
            return Some(330);
        }
        330 => {
            return Some(331);
        }
        331 => {
            return Some(if (l.v153 != 0_i64) { 332 } else { 333 });
        }
        332 => {
            let _ = free(&[0_i64]);
            return Some(333);
        }
        333 => {
            return Some(if ((l.v80 as i64) != 0_i64) { 334 } else { 339 });
        }
        334 => {
            l.v108 = (l.srcb.wrapping_add(1_i64));
            return Some(335);
        }
        335 => {
            return Some(if ((l.v108.wrapping_sub(1_i64)) != 0_i64) { 336 } else { 337 });
        }
        336 => {
            let _ = free(&[0_i64]);
            return Some(337);
        }
        337 => {
            l.v108 = (l.v108 as i64).wrapping_add(3_i64);
            l.v80 = (l.v80 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v80 as i64) != 0_i64) { 335 } else { 338 });
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(if (l.v154 != 0_i64) { 340 } else { 341 });
        }
        340 => {
            let _ = free(&[0_i64]);
            return Some(341);
        }
        341 => {
            return Some(if (l.v155 != 0_i64) { 342 } else { 343 });
        }
        342 => {
            let _ = free(&[0_i64]);
            return Some(343);
        }
        343 => {
            return Some(if (l.v156 != 0_i64) { 344 } else { 345 });
        }
        344 => {
            let _ = free(&[0_i64]);
            return Some(345);
        }
        345 => {
            return Some(if ((l.v78 as i64) != 0_i64) { 346 } else { 351 });
        }
        346 => {
            l.v109 = (l.v134.wrapping_add(1_i64));
            return Some(347);
        }
        347 => {
            return Some(if ((l.v109.wrapping_sub(1_i64)) != 0_i64) { 348 } else { 349 });
        }
        348 => {
            let _ = free(&[0_i64]);
            return Some(349);
        }
        349 => {
            l.v109 = (l.v109 as i64).wrapping_add(3_i64);
            l.v78 = (l.v78 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v78 as i64) != 0_i64) { 347 } else { 350 });
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(if (l.v157 != 0_i64) { 352 } else { 353 });
        }
        352 => {
            let _ = free(&[0_i64]);
            return Some(353);
        }
        353 => {
            l.v35 = l.v159;
            l.v110 = l.v144;
            return Some(if (l.v158 != 0_i64) { 354 } else { 355 });
        }
        354 => {
            let _ = free(&[0_i64]);
            return Some(355);
        }
        355 => {
            l.v36 = ((l.v77 as i64) as i32);
            return Some(if (l.v28 != 0_i64) { 356 } else { 357 });
        }
        356 => {
            let _ = free(&[0_i64]);
            return Some(357);
        }
        357 => {
            return Some(358);
        }
        358 => {
            return Some(if ((l.v35.wrapping_sub(1_i64)) <= -3_i64) { 359 } else { 360 });
        }
        359 => {
            let _ = free(&[0_i64]);
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x139d8d0 | source=crates/kr-platform/src/collate.rs:131 | blocks=360..366
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
fn sub_139d8d0_part9(l: &mut Locals139D8D0, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1e49430 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            l.v111 = l.v145;
            return Some(if (l.v150 != 0_i64) { 361 } else { 362 });
        }
        361 => {
            let _ = free(&[0_i64]);
            return Some(362);
        }
        362 => {
            return Some(if (l.v111 != 0_i64) { 363 } else { 364 });
        }
        363 => {
            let _ = free(&[0_i64]);
            return Some(364);
        }
        364 => {
            let _ = sub_1e49430(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [((l.v147 as i64).wrapping_add(8_i64))]); 0_i64 }), 0_i64]);
            let _ = ((l.a1.wrapping_add(4_i64)), 1_i64);
            let _ = (l.a1, -1_i64);
            l._ret = l.a1;
            return None;
        }
        365 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x139d8d0 | size=3996B | source=crates/kr-platform/src/collate.rs:131
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code)]
pub fn sub_139d8d0(mut a1: i64, mut a2: i64, mut a3: u64, mut a4: i32) -> i64 {
    let mut l = Locals139D8D0 {
        a1,
        a2,
        a3,
        a4,
        i: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        ptra: 0_i64,
        s1: 0_i64,
        s2: 0_i64,
        si128: 0_i128,
        src: 0_i64,
        srca: 0_i64,
        srcb: 0_i64,
        v10: 0_i128,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i32,
        v103: false,
        v104: 0_i64,
        v105: 0_u64,
        v106: 0_i64,
        v107: 0_i32,
        v108: 0_i64,
        v109: 0_i64,
        v11: 0_i128,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_u64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_u64,
        v117: 0_u64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i128,
        v120: 0_u64,
        v121: 0_i64,
        v122: 0.0_f64,
        v123: 0_i32,
        v124: 0_i64,
        v125: false,
        v13: 0_u64,
        v132: 0_i8,
        v133: 0_i64,
        v134: 0_i64,
        v136: 0_i128,
        v137: 0_i64,
        v138: 0_i64,
        v139: 0_u64,
        v14: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i128,
        v147: 0_i128,
        v148: 0_u64,
        v149: 0_u64,
        v15: 0_u64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i64,
        v16: 0_u64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_u64,
        v164: 0_i64,
        v165: 0_i64,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_u64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_i128,
        v20: 0_i128,
        v21: 0_i128,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_u64,
        v26: 0_u64,
        v28: 0_i64,
        v29: 0_u32,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_u64,
        v33: 0_u32,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i32,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_i32,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i64,
        v46: 0_i128,
        v47: 0_i128,
        v48: 0_i128,
        v49: 0_i128,
        v5: 0_u64,
        v50: 0_i128,
        v51: 0_i64,
        v52: 0_i128,
        v53: 0_i128,
        v54: 0_i128,
        v55: 0_i128,
        v56: 0_i8,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i8,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i64,
        v64: false,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_u64,
        v69: 0_u64,
        v7: 0_i64,
        v70: 0_i64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_u8,
        v74: false,
        v75: false,
        v76: 0_u32,
        v77: 0_i8,
        v78: 0_u64,
        v79: 0_u64,
        v8: 0_i128,
        v80: 0_u64,
        v81: 0_u64,
        v82: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v86: false,
        v87: false,
        v88: 0_i64,
        v89: 0_u64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i64,
        v93: 0_i64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u32,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_139d8d0_part0(&mut l, _pc),
            1 => sub_139d8d0_part1(&mut l, _pc),
            2 => sub_139d8d0_part2(&mut l, _pc),
            3 => sub_139d8d0_part3(&mut l, _pc),
            4 => sub_139d8d0_part4(&mut l, _pc),
            5 => sub_139d8d0_part5(&mut l, _pc),
            6 => sub_139d8d0_part6(&mut l, _pc),
            7 => sub_139d8d0_part7(&mut l, _pc),
            8 => sub_139d8d0_part8(&mut l, _pc),
            9 => sub_139d8d0_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
