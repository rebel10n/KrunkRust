// RECONSTRUCTED FROM SHIPPED ARTIFACTS, NOT ORIGINAL SOURCE
// Source path: crates/kr-data/src/fetch.rs
// Binary presence: linux-x64-krunker, macos-arm64-krunker, macos-x86_64-krunker, windows-x64-krunker.exe

// --- GENERATED STUBS (from _meta/FUNCTION-MANIFEST.json) ---

// split-locals | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=255 | chunks=7
#[allow(dead_code)]
struct Locals6EFC40 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest: i64,
    n: u64,
    ptr: i64,
    result: i8,
    size: u64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: u32,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v11: i64,
    v110: i64,
    v111: i64,
    v112: i64,
    v113: i64,
    v114: i64,
    v115: u64,
    v116: i8,
    v117: i8,
    v118: i64,
    v119: i64,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: i8,
    v123: i64,
    v126: u64,
    v127: i64,
    v128: i64,
    v13: i32,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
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
    v148: i64,
    v149: i64,
    v15: u32,
    v150: i64,
    v16: bool,
    v17: i64,
    v18: i32,
    v19: i64,
    v20: i64,
    v21: i64,
    v22: i64,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i32,
    v27: i64,
    v28: i32,
    v29: i32,
    v3: u64,
    v30: u64,
    v31: i64,
    v32: i32,
    v33: i64,
    v34: u32,
    v35: bool,
    v36: i64,
    v37: i64,
    v38: i64,
    v39: i64,
    v4: u64,
    v40: i64,
    v41: i64,
    v42: i64,
    v43: i64,
    v44: u64,
    v45: i8,
    v47: i64,
    v48: i64,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i8,
    v53: i64,
    v54: i64,
    v55: i64,
    v56: i64,
    v57: u64,
    v58: u64,
    v59: i64,
    v60: i32,
    v61: i8,
    v62: i64,
    v63: i64,
    v64: i8,
    v65: i64,
    v66: i64,
    v67: i64,
    v68: i64,
    v69: i64,
    v7: i64,
    v70: u64,
    v71: u64,
    v72: i64,
    v73: i32,
    v74: i8,
    v75: u64,
    v76: i64,
    v77: bool,
    v78: u64,
    v79: i64,
    v8: i64,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u64,
    v86: u64,
    v87: i64,
    v88: i32,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i64,
    v92: i8,
    v93: u64,
    v94: i64,
    v95: u64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i8,
}

// split-helper 1/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part0(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5eb560 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v148 = 0_i64;
            let _ = ((l.v143.wrapping_add(1_i64)), 0_i64);
            l.v136 = l.a1;
            return Some(if ((l.a2.wrapping_add(1648_i64)) != 0_i64) { 1 } else { 14 });
        }
        1 => {
            return Some(if ((l.a2.wrapping_add(1648_i64)) == 3_i64) { 2 } else { 13 });
        }
        2 => {
            l.v7 = (l.a2.wrapping_add(216_i64));
            l.v8 = (l.a2.wrapping_add(4_i64));
            l.n = ((l.a2.wrapping_add(27_i64)) as u64);
            return Some(match l.v7 {
                0_i64 => 4, /* unrecovered variant at 0x6efc40 */
                1_i64 => 6, /* unrecovered variant at 0x6efc40 */
                2_i64 => 7, /* unrecovered variant at 0x6efc40 */
                3_i64 => 8, /* unrecovered variant at 0x6efc40 */
                4_i64 => 10, /* unrecovered variant at 0x6efc40 */
                _ => 12, /* unrecovered default arm at 0x6efc40 */
            });
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v9 = (l.a2.wrapping_add(10_i64));
            l.v10 = (l.a2.wrapping_add(11_i64));
            l.v11 = (l.a2.wrapping_add(12_i64));
            l.v12 = (l.a2.wrapping_add(13_i64));
            l.v13 = ((l.a2.wrapping_add(52_i64)) as i32);
            l.v14 = (l.a2.wrapping_add(14_i64));
            return Some(15);
        }
        5 => {
            return Some(6);
        }
        6 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(7);
        }
        7 => {
            let _ = BUG(&[]);
            return Some(8);
        }
        8 => {
            l.v123 = (l.a2.wrapping_add(4_i64));
            return Some(39);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.v17 = (l.a2.wrapping_add(35_i64));
            return Some(71);
        }
        11 => {
            return Some(12);
        }
        12 => {
            return Some(13);
        }
        13 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(14);
        }
        14 => {
            l.v9 = l.a2;
            l.v10 = (l.a2.wrapping_add(1_i64));
            let _ = ((l.a2.wrapping_add(2_i64)), l.a2);
            let _ = ((l.a2.wrapping_add(3_i64)), l.v10);
            l.v8 = (l.a2.wrapping_add(4_i64));
            let _ = ((l.a2.wrapping_add(4_i64)), -1_i64);
            let _ = ((l.a2.wrapping_add(7_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(9_i64)), 72340172838076673_i64);
            let _ = ((l.a2.wrapping_add(10_i64)), l.v9);
            let _ = ((l.a2.wrapping_add(11_i64)), l.v10);
            l.v11 = 0_i64;
            let _ = ((l.a2.wrapping_add(12_i64)), 0_i64);
            let _ = ((l.a2.wrapping_add(13_i64)), 1_i64);
            let _ = ((l.a2.wrapping_add(14_i64)), 300_i64);
            let _ = ((l.a2.wrapping_add(52_i64)), 3_i64);
            l.n = ((l.a2.wrapping_add(27_i64)) as u64);
            let _ = ((l.a2.wrapping_add(216_i64)), 0_i64);
            l.v12 = 1_i64;
            l.v13 = (3_i64 as i32);
            l.v14 = 300_i64;
            return Some(15);
        }
        15 => {
            let _ = ((l.a2.wrapping_add(17_i64)), (l.a2.wrapping_add(9_i64)));
            let _ = ((l.a2.wrapping_add(15_i64)), (l.a2.wrapping_add(7_i64)));
            let _ = ((l.a2.wrapping_add(18_i64)), l.v9);
            let _ = ((l.a2.wrapping_add(19_i64)), l.v10);
            let _ = ((l.a2.wrapping_add(20_i64)), l.v11);
            let _ = ((l.a2.wrapping_add(21_i64)), l.v12);
            let _ = ((l.a2.wrapping_add(11_i64)), l.v8);
            let _ = ((l.a2.wrapping_add(24_i64)), (l.v8.wrapping_add(2_i64)));
            let _ = ((l.a2.wrapping_add(53_i64)), (l.v13 as i64));
            let _ = ((l.a2.wrapping_add(25_i64)), l.v14);
            l.v15 = ((l.a2.wrapping_add(120_i64)) as u32);
            l.v16 = ((if ((l.v15 as i64) == 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) >= 10_i64) { 16 } else { 28 });
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if ((l.v16 as i64) != 0_i64) { 18 } else { 19 });
        }
        18 => {
            l.v18 = ((l.a2.wrapping_add(121_i64)) as i32);
            let _ = ((l.v144.wrapping_add(3_i64)), (l.a2.wrapping_add(31_i64)));
            l.v144 = (((((l.v144 as i64) >> 32) << 32) | (((l.v18 as i64) as u32) as i64)));
            l.size = ((l.a2.wrapping_add(16_i64)) as u64);
            l.v126 = ((l.a2.wrapping_add(136_i64)) as u64);
            return Some(26);
        }
        19 => {
            l.v126 = ((l.a2.wrapping_add(17_i64)) as u64);
            return Some(if ((l.v126 as i64) != 0_i64) { 20 } else { 24 });
        }
        20 => {
            l.v116 = ((l.v15 as i64) as i8);
            l.v19 = l.v14;
            l.v5 = (l.a2.wrapping_add(16_i64));
            l.v20 = malloc(&[0_i64]);
            return Some(if (l.v20 != 0_i64) { 21 } else { 22 });
        }
        21 => {
            l.size = (l.v20 as u64);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v14 = l.v19;
            l.v15 = ((((((l.v15 as i64) >> 8) << 8) | (((l.v116 as i64) as u8) as i64))) as u32);
            return Some(23);
        }
        22 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(23);
        }
        23 => {
            return Some(25);
        }
        24 => {
            l.size = (1_i64 as u64);
            return Some(25);
        }
        25 => {
            return Some(26);
        }
        26 => {
            return Some(31);
        }
        27 => {
            return Some(28);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(if true { 30 } else { 92 });
        }
        30 => {
            return Some(31);
        }
        31 => {
            l.v123 = l.v8;
            let _ = qmemcpy(&[l.v132, l.v144, 7_i64]);
            l.v21 = (l.a2.wrapping_add(18_i64));
            l.v22 = (l.a2.wrapping_add(19_i64));
            l.v23 = (l.a2.wrapping_add(20_i64));
            l.v3 = ((l.a2.wrapping_add(21_i64)) as u64);
            l.v24 = -1_i64;
            return Some(if ((l.a2.wrapping_add(22_i64)) != -1_i64) { 32 } else { 38 });
        }
        32 => {
            l.v5 = (l.a2.wrapping_add(24_i64));
            l.v4 = (1_i64 as u64);
            l.v24 = 0_i64;
            l.v14 = 0_i64;
            return Some(if (l.v5 != 0_i64) { 33 } else { 37 });
        }
        33 => {
            l.v127 = (l.a2.wrapping_add(19_i64));
            l.v117 = ((l.v15 as i64) as i8);
            l.src = (l.a2.wrapping_add(23_i64));
            l.v25 = malloc(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 34 } else { 36 });
        }
        34 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(216);
        }
        35 => {
            return Some(36);
        }
        36 => {
            l.v4 = (l.v25 as u64);
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            l.v24 = l.v5;
            l.v14 = l.v5;
            l.v15 = ((((((l.v15 as i64) >> 8) << 8) | (((l.v117 as i64) as u8) as i64))) as u32);
            l.v22 = l.v127;
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = qmemcpy(&[l.v131, l.v132, 7_i64]);
            let _ = ((l.a2.wrapping_add(28_i64)), l.v24);
            l.v115 = ((l.v4 as i64) as u64);
            let _ = ((l.a2.wrapping_add(29_i64)), (l.v4 as i64));
            l.v127 = l.v14;
            let _ = ((l.a2.wrapping_add(30_i64)), l.v14);
            let _ = ((l.a2.wrapping_add(248_i64)), (l.v15 as i64));
            l.v26 = ((l.v131.wrapping_add(3_i64)) as i32);
            let _ = ((l.a2.wrapping_add(249_i64)), l.v131);
            let _ = ((l.a2.wrapping_add(63_i64)), (l.v26 as i64));
            let _ = ((l.a2.wrapping_add(32_i64)), (l.size as i64));
            let _ = ((l.a2.wrapping_add(33_i64)), (l.v126 as i64));
            let _ = ((l.a2.wrapping_add(34_i64)), l.v21);
            let _ = ((l.a2.wrapping_add(35_i64)), l.v22);
            let _ = ((l.a2.wrapping_add(36_i64)), l.v23);
            let _ = ((l.a2.wrapping_add(37_i64)), (l.v3 as i64));
            let _ = ((l.a2.wrapping_add(328_i64)), 0_i64);
            return Some(39);
        }
        39 => {
            let _ = sub_5eb560(&[0_i64, (0_i64.wrapping_add(28_i64)), l.a3]);
            l.v27 = l.v144;
            return Some(if (l.v144 == -2_i64) { 40 } else { 43 });
        }
        _ => None,
    }
}

// split-helper 2/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part1(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _bittest = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172730 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18308d0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d16b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d1bc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d1f80 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d2a20 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v45 = (3_i64 as i8);
            return Some(41);
        }
        41 => {
            let _ = ((l.n as i64), (l.v45 as i64));
            let _ = (l.v136, -1_i64);
            l.result = (3_i64 as i8);
            return Some(253);
        }
        42 => {
            return Some(43);
        }
        43 => {
            let _ = qmemcpy(&[l.v133, l.v145, 24_i64]);
            let _ = qmemcpy(&[l.v130, l.v146, 24_i64]);
            let _ = sub_5e8e10(&[(0_i64.wrapping_add(28_i64))]);
            return Some(if (l.v27 == -1_i64) { 44 } else { 46 });
        }
        44 => {
            return Some(92);
        }
        45 => {
            return Some(46);
        }
        46 => {
            let _ = ((l.a2.wrapping_add(28_i64)), l.v27);
            let _ = qmemcpy(&[(l.a2.wrapping_add(29_i64)), l.v133, 24_i64]);
            let _ = qmemcpy(&[(l.a2.wrapping_add(32_i64)), l.v130, 24_i64]);
            return Some(if (((l.a2.wrapping_add(53_i64)) == 0_i64) || ((((({ l.v28 = ((l.a2.wrapping_add(136_i64)) as i32); (l.v28 as i64) }).wrapping_sub(500_i64)) > 24_i64) || ({ let _ = ({ l.v29 = (20971549_i64 as i32); (l.v29 as i64) }); (!(_bittest(&[(l.v29 as i64), ((l.v28 as i64).wrapping_sub(500_i64))]) != 0_i64)) })) && ((l.v28 as i64) != 408_i64))) { 47 } else { 52 });
        }
        47 => {
            let _ = qmemcpy(&[l.dest, l.v133, 24_i64]);
            let _ = qmemcpy(&[l.v135, l.v130, 24_i64]);
            return Some(if ((l.a2.wrapping_add(22_i64)) > 0_i64) { 48 } else { 50 });
        }
        48 => {
            return Some(94);
        }
        49 => {
            return Some(50);
        }
        50 => {
            return Some(96);
        }
        51 => {
            return Some(52);
        }
        52 => {
            l.v30 = ((l.a2.wrapping_add(25_i64)) as u64);
            l.v31 = sub_18308d0(&[0_i64]);
            l.v33 = (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } }).wrapping_add(l.v31));
            return Some(if (!((if (({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_div(_d) } })).overflowing_add(l.v31).1 { 1_i64 } else { 0_i64 }) != 0_i64)) { 53 } else { 60 });
        }
        53 => {
            l.v34 = (((1000000_i64.wrapping_mul(({ let _d = 1000_i64; if _d == 0 { 0_i64 } else { (l.v30 as i64).wrapping_rem(_d) } }))).wrapping_add((l.v32 as i64))) as u32);
            return Some(if ((l.v34 as i64) < 1000000000_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(70);
        }
        55 => {
            return Some(56);
        }
        56 => {
            l.v35 = ((if (1_i64).overflowing_add(0_i64).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if (!((l.v35 as i64) != 0_i64)) { 57 } else { 59 });
        }
        57 => {
            return Some(68);
        }
        58 => {
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v103 = sub_18308d0(&[0_i64]);
            l.v33 = (l.v103.wrapping_add(946080000_i64));
            return Some(if ((if (946080000_i64).overflowing_add(l.v103).1 { 1_i64 } else { 0_i64 }) != 0_i64) { 61 } else { 63 });
        }
        61 => {
            return Some(66);
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v34 = ((l.v104 as i64) as u32);
            return Some(if ((l.v104 as i64) >= 1000000000_i64) { 64 } else { 69 });
        }
        64 => {
            l.v35 = ((if (1_i64).overflowing_add(l.v33).1 { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v33 = (l.v103.wrapping_add(946080001_i64));
            return Some(if ((l.v35 as i64) != 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(66);
        }
        66 => {
            let _ = sub_172730(&[(0_i64.wrapping_add(48304751_i64)), 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(67);
        }
        67 => {
            return Some(68);
        }
        68 => {
            l.v34 = ((l.v34 as i64).wrapping_sub(1000000000_i64) as u32);
            return Some(69);
        }
        69 => {
            return Some(70);
        }
        70 => {
            l.v36 = sub_3d1f80(&[]);
            l.v17 = sub_3d1bc0(&[0_i64, 0_i64, 0_i64]);
            let _ = ((l.a2.wrapping_add(35_i64)), l.v17);
            l.v8 = l.v123;
            return Some(71);
        }
        71 => {
            return Some(if (sub_3d2a20(&[0_i64, 0_i64]) != 0_i64) { 72 } else { 74 });
        }
        72 => {
            l.v45 = (4_i64 as i8);
            return Some(41);
        }
        73 => {
            return Some(74);
        }
        74 => {
            let _ = sub_3d1d60(&[(0_i64.wrapping_add(35_i64))]);
            l.v37 = (l.a2.wrapping_add(35_i64));
            return Some(if ((l.v37 != 0_i64) && (_InterlockedDecrement64(&[l.v37]) == 0_i64)) { 75 } else { 76 });
        }
        75 => {
            let _ = sub_3d16b0(&[(0_i64.wrapping_add(35_i64))]);
            return Some(76);
        }
        76 => {
            let _ = (((l.a2.wrapping_add(53_i64)).wrapping_neg()).wrapping_neg());
            let _ = ((l.a2.wrapping_add(25_i64)), 2_i64);
            return Some(if ((l.a2.wrapping_add(28_i64)) != 0_i64) { 77 } else { 78 });
        }
        77 => {
            let _ = free(&[(0_i64.wrapping_add(29_i64))]);
            return Some(78);
        }
        78 => {
            l.v38 = (l.a2.wrapping_add(32_i64));
            l.v5 = (l.a2.wrapping_add(33_i64));
            return Some(if (l.v5 != 0_i64) { 79 } else { 86 });
        }
        79 => {
            l.v39 = (l.v38.wrapping_add(4_i64));
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part2(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e93b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(if ((l.v39.wrapping_sub(4_i64)) != 0_i64) { 81 } else { 82 });
        }
        81 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v39.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(82);
        }
        82 => {
            return Some(if ((l.v39.wrapping_sub(1_i64)) != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = free(&[0_i64]);
            return Some(84);
        }
        84 => {
            l.v39 = (l.v39 as i64).wrapping_add(6_i64);
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v5 != 0_i64) { 80 } else { 85 });
        }
        85 => {
            return Some(86);
        }
        86 => {
            return Some(if ((l.a2.wrapping_add(31_i64)) != 0_i64) { 87 } else { 88 });
        }
        87 => {
            let _ = free(&[0_i64]);
            return Some(88);
        }
        88 => {
            l.v4 = ((l.v115 as i64) as u64);
            l.v14 = l.v127;
            l.v15 = ((l.a2.wrapping_add(120_i64)) as u32);
            l.v16 = ((if ((l.v15 as i64) == 10_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(if ((l.v15 as i64) >= 10_i64) { 89 } else { 91 });
        }
        89 => {
            return Some(17);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(29);
        }
        92 => {
            let _ = qmemcpy(&[l.dest, l.v133, 24_i64]);
            return Some(if ((l.a2.wrapping_add(22_i64)) > 0_i64) { 93 } else { 95 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = free(&[(0_i64.wrapping_add(23_i64))]);
            return Some(95);
        }
        95 => {
            return Some(96);
        }
        96 => {
            return Some(if (((l.a2.wrapping_add(120_i64)) >= 11_i64) && ((l.a2.wrapping_add(17_i64)) != 0_i64)) { 97 } else { 98 });
        }
        97 => {
            let _ = free(&[(0_i64.wrapping_add(16_i64))]);
            return Some(98);
        }
        98 => {
            let _ = qmemcpy(&[l.v128, l.dest, 0_i64]);
            let _ = qmemcpy(&[l.v142, l.v135, 24_i64]);
            let _ = ((l.n as i64), 1_i64);
            let _ = qmemcpy(&[l.v140, l.v128, 0_i64]);
            let _ = qmemcpy(&[l.v143, l.v142, 24_i64]);
            let _ = sub_6e93b0(&[0_i64]);
            return Some(if (l.v27 == -1_i64) { 99 } else { 101 });
        }
        99 => {
            let _ = qmemcpy(&[l.v134, l.v140, 24_i64]);
            l.v47 = 2_i64;
            return Some(252);
        }
        100 => {
            return Some(101);
        }
        101 => {
            let _ = qmemcpy(&[l.v139, l.v143, 0_i64]);
            let _ = qmemcpy(&[l.ptr, l.v140, 0_i64]);
            l.v137 = l.v27;
            return Some(if (((((l.v143.wrapping_add(2_i64)) as u16) as i64).wrapping_sub(200_i64)) >= 100_i64) { 102 } else { 119 });
        }
        102 => {
            l.v144 = (l.v139.wrapping_add(2_i64));
            let _ = ((l.v145.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(1_i64)), (l.a2.wrapping_add(2_i64)));
            let _ = ((l.v145.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            return Some(if (l.v137 == 0_i64) { 103 } else { 116 });
        }
        103 => {
            return Some(104);
        }
        104 => {
            l.v48 = (l.v139.wrapping_add(0_i64));
            l.v5 = (l.v139.wrapping_add(1_i64));
            return Some(if ((l.v139.wrapping_add(1_i64)) != 0_i64) { 105 } else { 112 });
        }
        105 => {
            l.v49 = ((l.v139.wrapping_add(0_i64)).wrapping_add(32_i64));
            l.v3 = (0_i64 as u64);
            return Some(106);
        }
        106 => {
            return Some(if ((l.v49.wrapping_sub(4_i64)) != 0_i64) { 107 } else { 108 });
        }
        107 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v49.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(108);
        }
        108 => {
            return Some(if ((l.v49.wrapping_sub(1_i64)) != 0_i64) { 109 } else { 110 });
        }
        109 => {
            let _ = free(&[0_i64]);
            return Some(110);
        }
        110 => {
            l.v49 = (l.v49 as i64).wrapping_add(6_i64);
            l.v5 = (l.v5 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v5 != 0_i64) { 106 } else { 111 });
        }
        111 => {
            return Some(112);
        }
        112 => {
            l.v47 = 2_i64;
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 113 } else { 114 });
        }
        113 => {
            let _ = free(&[0_i64]);
            return Some(114);
        }
        114 => {
            return Some(252);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(104);
        }
        118 => {
            return Some(119);
        }
        119 => {
            l.v40 = (l.ptr.wrapping_add(0_i64));
            l.v41 = (l.ptr.wrapping_add(1_i64));
            l.v144 = (l.ptr.wrapping_add(0_i64));
            let _ = ((l.v145.wrapping_add(0_i64)), (l.ptr.wrapping_add(1_i64)));
            let _ = ((l.v145.wrapping_add(1_i64)), 0_i64);
            let _ = sub_a59460(&[0_i64, 0_i64]);
            return Some(if ((((l.v135.wrapping_add(0_i64)) as u8) as i64) == 255_i64) { 120 } else { 140 });
        }
        _ => None,
    }
}

// split-helper 4/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part3(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            l.v51 = (l.v135.wrapping_add(1_i64));
            let _ = ((l.v128.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v128.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v128.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.v130.wrapping_add(0_i64)), l.v128);
            let _ = ((l.v130.wrapping_add(1_i64)), 0_i64);
            return Some(if (((l.v135.wrapping_add(1_i64)).wrapping_add(3_i64)) != 0_i64) { 121 } else { 122 });
        }
        121 => {
            l.v144 = (l.v135.wrapping_add(1_i64));
            let _ = ((l.v145.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v145.wrapping_add(1_i64)), ((l.v135.wrapping_add(1_i64)).wrapping_add(24_i64)));
            let _ = ((l.v145.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v146.wrapping_add(0_i64)), ((l.v135.wrapping_add(1_i64)).wrapping_add(32_i64)));
            let _ = ((l.v146.wrapping_add(1_i64)), 0_i64);
            l.v52 = (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(123);
        }
        122 => {
            l.v52 = (sub_1774c90(&[(0_i64.wrapping_add(1_i64)), 0_i64]) as i8);
            return Some(123);
        }
        123 => {
            return Some(if ((l.v52 as i64) != 0_i64) { 124 } else { 126 });
        }
        124 => {
            return Some(233);
        }
        125 => {
            return Some(126);
        }
        126 => {
            l.v3 = ((l.v128.wrapping_add(1_i64)) as u64);
            l.v44 = ((l.v128.wrapping_add(0_i64)) as u64);
            l.v93 = ((l.v128.wrapping_add(2_i64)) as u64);
            return Some(if (l.v51 == 1_i64) { 127 } else { 130 });
        }
        127 => {
            l.v94 = ((l.v51.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v94.wrapping_sub(2_i64)) >= 2_i64) && (l.v94 != 0_i64)) { 128 } else { 129 });
        }
        128 => {
            let _ = (({ let _ = (0_i64, [(l.v51.wrapping_add(1_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(129);
        }
        129 => {
            return Some(133);
        }
        130 => {
            return Some(if ((l.v51 == 0_i64) && ((l.v51.wrapping_add(2_i64)) != 0_i64)) { 131 } else { 132 });
        }
        131 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v51.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(132);
        }
        132 => {
            return Some(133);
        }
        133 => {
            let _ = free(&[0_i64]);
            return Some(134);
        }
        134 => {
            l.v4 = ((l.v93 as i64) as u64);
            return Some(135);
        }
        135 => {
            let _ = ((l.v134.wrapping_add(0_i64)), (l.v44 as i64));
            let _ = ((l.v134.wrapping_add(1_i64)), (l.v3 as i64));
            let _ = ((l.v134.wrapping_add(2_i64)), (l.v4 as i64));
            return Some(if (l.v27 == 0_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(104);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(117);
        }
        139 => {
            return Some(140);
        }
        140 => {
            let _ = qmemcpy(&[l.v133, l.v135, 0_i64]);
            l.v42 = (l.v135.wrapping_add(1_i64));
            l.src = 0_i64;
            return Some(if (((((l.v135.wrapping_add(0_i64)) as u8) as i64) != 5_i64) || ((l.v135.wrapping_add(1_i64)) == 0_i64)) { 141 } else { 143 });
        }
        141 => {
            l.size = (11_i64 as u64);
            return Some(211);
        }
        142 => {
            return Some(143);
        }
        143 => {
            l.v141 = l.v40;
            l.n = (l.v41 as u64);
            l.size = (11_i64 as u64);
            l.v126 = ((l.v135.wrapping_add(2_i64)) as u64);
            l.v123 = (l.v135.wrapping_add(2_i64));
            l.v118 = (l.v135.wrapping_add(1_i64));
            return Some(144);
        }
        144 => {
            l.v53 = (l.v42.wrapping_add(360_i64));
            l.v110 = l.v42;
            l.v127 = (l.v42.wrapping_add(313_i64));
            l.v54 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v127))));
            l.v55 = -1_i64;
            return Some(145);
        }
        145 => {
            return Some(if (l.v54 == 0_i64) { 146 } else { 152 });
        }
        146 => {
            l.v55 = l.v127;
            return Some(147);
        }
        147 => {
            return Some(if (l.v123 == 0_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(162);
        }
        149 => {
            return Some(150);
        }
        150 => {
            l.v123 = (l.v123 as i64).wrapping_sub(1_i64) as i64;
            l.v42 = (l.v110.wrapping_add((l.v55.wrapping_add(79_i64))));
            return Some(144);
        }
        151 => {
            return Some(152);
        }
        152 => {
            l.v56 = (l.v53.wrapping_add(24_i64));
            l.v57 = ((l.v53.wrapping_add(2_i64)) as u64);
            l.v58 = (((l.v57 as i64).wrapping_sub(4_i64)) as u64);
            return Some(if ((l.v57 as i64) >= 4_i64) { 153 } else { 154 });
        }
        153 => {
            l.v57 = (4_i64 as u64);
            return Some(154);
        }
        154 => {
            l.v59 = ((l.v58 as i64).wrapping_neg());
            l.v60 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v53.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v60 as i64) != 0_i64) { 155 } else { 156 });
        }
        155 => {
            l.v59 = (l.v60 as i64);
            return Some(156);
        }
        156 => {
            l.v61 = (((if (l.v59 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v59 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v55 = (l.v55 as i64).wrapping_add(1_i64) as i64;
            l.v54 = (l.v54 as i64).wrapping_sub(24_i64);
            l.v53 = l.v56;
            return Some(if ((l.v61 as i64) == 1_i64) { 145 } else { 157 });
        }
        157 => {
            return Some(if ((l.v61 as i64) != 0_i64) { 158 } else { 160 });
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

// split-helper 5/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part4(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let memcmp = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            l.v62 = (4_i64.wrapping_mul(l.v55));
            return Some(if ((((l.v110.wrapping_add(l.v62)) as u8) as i64) != 5_i64) { 161 } else { 218 });
        }
        161 => {
            return Some(162);
        }
        162 => {
            l.v65 = l.v118;
            return Some(163);
        }
        163 => {
            return Some(if (2_i64 != 0_i64) { 164 } else { 182 });
        }
        164 => {
            l.v66 = (l.v65.wrapping_add(360_i64));
            l.v119 = l.v65;
            l.v111 = (l.v65.wrapping_add(313_i64));
            l.v67 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v111))));
            l.v68 = -1_i64;
            return Some(165);
        }
        165 => {
            return Some(if (l.v67 == 0_i64) { 166 } else { 168 });
        }
        166 => {
            l.v68 = l.v111;
            l.v76 = l.v119;
            l.v75 = ((l.v126 as i64) as u64);
            return Some(175);
        }
        167 => {
            return Some(168);
        }
        168 => {
            l.v69 = (l.v66.wrapping_add(24_i64));
            l.v70 = ((l.v66.wrapping_add(2_i64)) as u64);
            l.v71 = (((l.v70 as i64).wrapping_sub(5_i64)) as u64);
            return Some(if ((l.v70 as i64) >= 5_i64) { 169 } else { 170 });
        }
        169 => {
            l.v70 = (5_i64 as u64);
            return Some(170);
        }
        170 => {
            l.v72 = ((l.v71 as i64).wrapping_neg());
            l.v73 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v66.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v73 as i64) != 0_i64) { 171 } else { 172 });
        }
        171 => {
            l.v72 = (l.v73 as i64);
            return Some(172);
        }
        172 => {
            l.v74 = (((if (l.v72 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v72 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v68 = (l.v68 as i64).wrapping_add(1_i64) as i64;
            l.v67 = (l.v67 as i64).wrapping_sub(24_i64);
            l.v66 = l.v69;
            return Some(if ((l.v74 as i64) == 1_i64) { 165 } else { 173 });
        }
        173 => {
            l.v75 = ((l.v126 as i64) as u64);
            return Some(if ((l.v74 as i64) != 0_i64) { 174 } else { 180 });
        }
        174 => {
            l.v76 = l.v119;
            return Some(175);
        }
        175 => {
            l.v77 = ((if ((l.v75 as i64) == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v78 = (((l.v75 as i64).wrapping_sub(1_i64)) as u64);
            return Some(if ((l.v77 as i64) != 0_i64) { 176 } else { 178 });
        }
        176 => {
            return Some(211);
        }
        177 => {
            return Some(178);
        }
        178 => {
            l.v126 = ((l.v78 as i64) as u64);
            l.v65 = (l.v76.wrapping_add(((8_i64.wrapping_mul(l.v68)).wrapping_add(632_i64))));
            return Some(163);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(182);
        }
        181 => {
            return Some(163);
        }
        182 => {
            l.v79 = (32_i64.wrapping_mul(l.v68));
            return Some(if ((l.v119.wrapping_add(l.v79)) == 5_i64) { 183 } else { 210 });
        }
        183 => {
            l.v80 = (l.v119.wrapping_add((l.v79.wrapping_add(8_i64))));
            return Some(if (l.v80 != 0_i64) { 184 } else { 209 });
        }
        184 => {
            l.v123 = (l.v119.wrapping_add((l.v79.wrapping_add(16_i64))));
            return Some(185);
        }
        185 => {
            l.v81 = (l.v80.wrapping_add(180_i64));
            l.v112 = l.v80;
            l.v120 = (l.v80.wrapping_add(313_i64));
            l.v82 = (3_i64.wrapping_mul((8_i64.wrapping_mul(l.v120))));
            l.v83 = -1_i64;
            return Some(186);
        }
        186 => {
            return Some(if (l.v82 == 0_i64) { 187 } else { 193 });
        }
        187 => {
            l.v83 = l.v120;
            return Some(188);
        }
        188 => {
            return Some(if (l.v123 == 0_i64) { 189 } else { 191 });
        }
        189 => {
            return Some(211);
        }
        190 => {
            return Some(191);
        }
        191 => {
            l.v123 = (l.v123 as i64).wrapping_sub(1_i64) as i64;
            l.v80 = (l.v112.wrapping_add(((4_i64.wrapping_mul(l.v83)).wrapping_add(316_i64))));
            return Some(185);
        }
        192 => {
            return Some(193);
        }
        193 => {
            l.v84 = (l.v81.wrapping_add(12_i64));
            l.v85 = ((l.v81.wrapping_add(2_i64)) as u64);
            l.v86 = (((l.v85 as i64).wrapping_sub(7_i64)) as u64);
            return Some(if ((l.v85 as i64) >= 7_i64) { 194 } else { 195 });
        }
        194 => {
            l.v85 = (7_i64 as u64);
            return Some(195);
        }
        195 => {
            l.v87 = ((l.v86 as i64).wrapping_neg());
            l.v88 = (memcmp(&[0_i64, ({ let _ = (0_i64, [(l.v81.wrapping_add(1_i64))]); 0_i64 }), 0_i64]) as i32);
            return Some(if ((l.v88 as i64) != 0_i64) { 196 } else { 197 });
        }
        196 => {
            l.v87 = (l.v88 as i64);
            return Some(197);
        }
        197 => {
            l.v92 = (((if (l.v87 > 0_i64) { 1_i64 } else { 0_i64 }).wrapping_sub((if (l.v87 < 0_i64) { 1_i64 } else { 0_i64 }))) as i8);
            l.v83 = (l.v83 as i64).wrapping_add(1_i64) as i64;
            l.v82 = (l.v82 as i64).wrapping_sub(24_i64);
            l.v81 = l.v84;
            return Some(if ((l.v92 as i64) == 1_i64) { 186 } else { 198 });
        }
        198 => {
            return Some(if ((l.v92 as i64) != 0_i64) { 199 } else { 201 });
        }
        199 => {
            return Some(188);
        }
        _ => None,
    }
}

// split-helper 6/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part5(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_16c9a0 = |_a: &[i64]| -> i64 { panic!("capacity overflow") };
    #[allow(non_snake_case)] let sub_1724b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(201);
        }
        201 => {
            l.v100 = (16_i64.wrapping_mul(l.v83));
            return Some(if ((((l.v112.wrapping_add(l.v100)) as u8) as i64) == 3_i64) { 202 } else { 208 });
        }
        202 => {
            l.v101 = (l.v112.wrapping_add(l.v100));
            l.v102 = (l.v112.wrapping_add((l.v100.wrapping_add(12_i64))));
            return Some(if (l.v102 < 0_i64) { 203 } else { 204 });
        }
        203 => {
            let _ = sub_16c9a0(&[0_i64, 0_i64, 0_i64]);
            return Some(204);
        }
        204 => {
            l.size = ((l.v101.wrapping_add(3_i64)) as u64);
            return Some(if (l.v102 == 0_i64) { 205 } else { 207 });
        }
        205 => {
            l.v3 = (1_i64 as u64);
            l.v4 = (0_i64 as u64);
            return Some(213);
        }
        206 => {
            return Some(207);
        }
        207 => {
            l.src = (l.v101.wrapping_add(2_i64));
            return Some(208);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            return Some(211);
        }
        211 => {
            l.v4 = ((l.size as i64) as u64);
            l.v43 = malloc(&[(l.size as i64)]);
            return Some(if (l.v43 != 0_i64) { 212 } else { 215 });
        }
        212 => {
            l.v3 = (l.v43 as u64);
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(213);
        }
        213 => {
            let _ = sub_9e0100(&[0_i64]);
            l.v44 = ((l.v4 as i64) as u64);
            return Some(135);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(216);
        }
        216 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(236);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = sub_a2a220(&[0_i64, (0_i64.wrapping_add(l.v62))]);
            l.v47 = l.v144;
            return Some(if (l.v144 == (0_i64.wrapping_add(2_i64))) { 219 } else { 234 });
        }
        219 => {
            l.v63 = (l.v145.wrapping_add(0_i64));
            let _ = ((l.v128.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v128.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v128.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v130.wrapping_add(2_i64)), 1610612768_i64);
            let _ = ((l.v130.wrapping_add(0_i64)), l.v128);
            let _ = ((l.v130.wrapping_add(1_i64)), 0_i64);
            return Some(if (((l.v145.wrapping_add(0_i64)).wrapping_add(3_i64)) != 0_i64) { 220 } else { 221 });
        }
        220 => {
            let _ = ((l.v135.wrapping_add(0_i64)), (l.v145.wrapping_add(0_i64)));
            let _ = ((l.v135.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v135.wrapping_add(2_i64)), ((l.v145.wrapping_add(0_i64)).wrapping_add(24_i64)));
            let _ = ((l.v135.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v135.wrapping_add(4_i64)), ((l.v145.wrapping_add(0_i64)).wrapping_add(32_i64)));
            let _ = ((l.v135.wrapping_add(5_i64)), 0_i64);
            l.v64 = (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(222);
        }
        221 => {
            l.v64 = (sub_1774c90(&[(0_i64.wrapping_add(0_i64)), 0_i64]) as i8);
            return Some(222);
        }
        222 => {
            return Some(if ((l.v64 as i64) == 0_i64) { 223 } else { 232 });
        }
        223 => {
            l.v3 = ((l.v128.wrapping_add(1_i64)) as u64);
            l.v44 = ((l.v128.wrapping_add(0_i64)) as u64);
            l.v93 = ((l.v128.wrapping_add(2_i64)) as u64);
            return Some(if (l.v63 == 1_i64) { 224 } else { 227 });
        }
        224 => {
            l.v108 = ((l.v63.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v108.wrapping_sub(2_i64)) >= 2_i64) && (l.v108 != 0_i64)) { 225 } else { 226 });
        }
        225 => {
            let _ = (({ let _ = (0_i64, [(l.v63.wrapping_add(1_i64))]); 0_i64 }).wrapping_sub(1_i64));
            return Some(226);
        }
        226 => {
            return Some(230);
        }
        227 => {
            return Some(if ((l.v63 == 0_i64) && ((l.v63.wrapping_add(2_i64)) != 0_i64)) { 228 } else { 229 });
        }
        228 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v63.wrapping_add(1_i64))]); 0_i64 })]);
            return Some(229);
        }
        229 => {
            return Some(230);
        }
        230 => {
            let _ = free(&[0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            return Some(134);
        }
        231 => {
            return Some(232);
        }
        232 => {
            return Some(233);
        }
        233 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(234);
        }
        234 => {
            l.v113 = (l.v145.wrapping_add(0_i64));
            l.v123 = (l.v145.wrapping_add(1_i64));
            l.v121 = (l.v145.wrapping_add(2_i64));
            let _ = memcpy(&[l.dest, 0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            let _ = memcpy(&[0_i64, 0_i64, ({ let _ = (0_i64, [l.v149]); 0_i64 })]);
            l.v95 = ((l.n as i64) as u64);
            return Some(if ((l.n as i64) > 9223372036854775784_i64) { 235 } else { 237 });
        }
        235 => {
            return Some(236);
        }
        236 => {
            let _ = sub_1724b0(&[0_i64, 0_i64, 0_i64]);
            return Some(237);
        }
        237 => {
            l.v96 = malloc(&[(({ let _ = (0_i64, [((l.n as i64).wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(if (l.v96 == 0_i64) { 238 } else { 239 });
        }
        238 => {
            let _ = sub_16c986(&[0_i64, (({ let _ = (0_i64, [((l.n as i64).wrapping_add(23_i64))]); 0_i64 }) & 9223372036854775800_i64)]);
            return Some(239);
        }
        239 => {
            l.v5 = l.v96;
            let _ = (l.v96, 1_i64);
            let _ = ((l.v96.wrapping_add(1_i64)), 1_i64);
            l.v97 = l.v141;
            let _ = memcpy(&[(0_i64.wrapping_add(16_i64)), 0_i64, 0_i64]);
            return Some(if (l.v27 != 0_i64) { 240 } else { 241 });
        }
        _ => None,
    }
}

// split-helper 7/7 | addr=0x6efc40 | source=crates/kr-data/src/fetch.rs:58 | blocks=240..255
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6efc40_part6(l: &mut Locals6EFC40, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            let _ = free(&[0_i64]);
            return Some(241);
        }
        241 => {
            let _ = ((l.v134.wrapping_add(0_i64)), l.v113);
            let _ = ((l.v134.wrapping_add(1_i64)), l.v123);
            let _ = ((l.v134.wrapping_add(2_i64)), l.v121);
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v114 = (l.v139.wrapping_add(0_i64));
            l.v98 = (l.v139.wrapping_add(1_i64));
            return Some(if ((l.v139.wrapping_add(1_i64)) != 0_i64) { 242 } else { 249 });
        }
        242 => {
            l.v99 = ((l.v139.wrapping_add(0_i64)).wrapping_add(32_i64));
            return Some(243);
        }
        243 => {
            return Some(if ((l.v99.wrapping_sub(4_i64)) != 0_i64) { 244 } else { 245 });
        }
        244 => {
            let _ = free(&[({ let _ = (0_i64, [(l.v99.wrapping_sub(3_i64))]); 0_i64 })]);
            return Some(245);
        }
        245 => {
            return Some(if ((l.v99.wrapping_sub(1_i64)) != 0_i64) { 246 } else { 247 });
        }
        246 => {
            let _ = free(&[0_i64]);
            return Some(247);
        }
        247 => {
            l.v99 = (l.v99 as i64).wrapping_add(6_i64);
            l.v98 = (l.v98 as i64).wrapping_sub(1_i64) as i64;
            return Some(if (l.v98 != 0_i64) { 243 } else { 248 });
        }
        248 => {
            return Some(249);
        }
        249 => {
            return Some(if ((l.ptr.wrapping_add(2_i64)) != 0_i64) { 250 } else { 251 });
        }
        250 => {
            let _ = free(&[0_i64]);
            return Some(251);
        }
        251 => {
            l.v3 = ((l.n as i64) as u64);
            return Some(252);
        }
        252 => {
            l.v50 = l.v136;
            let _ = (l.v136, l.v47);
            let _ = qmemcpy(&[(l.v50.wrapping_add(1_i64)), l.v134, 24_i64]);
            let _ = memcpy(&[(0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
            let _ = ((l.v50.wrapping_add(258_i64)), l.v5);
            let _ = ((l.v50.wrapping_add(259_i64)), (l.v3 as i64));
            l.result = (1_i64 as i8);
            return Some(253);
        }
        253 => {
            let _ = ((l.a2.wrapping_add(1648_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        254 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6efc40 | size=4546B | source=crates/kr-data/src/fetch.rs:58
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6efc40(mut a1: i64, mut a2: i64, mut a3: i64) -> i8 {
    let mut l = Locals6EFC40 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        n: 0_u64,
        ptr: 0_i64,
        result: 0_i8,
        size: 0_u64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_u32,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i64,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i64,
        v115: 0_u64,
        v116: 0_i8,
        v117: 0_i8,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: 0_i8,
        v123: 0_i64,
        v126: 0_u64,
        v127: 0_i64,
        v128: 0_i64,
        v13: 0_i32,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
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
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_u32,
        v150: 0_i64,
        v16: false,
        v17: 0_i64,
        v18: 0_i32,
        v19: 0_i64,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i64,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i32,
        v27: 0_i64,
        v28: 0_i32,
        v29: 0_i32,
        v3: 0_u64,
        v30: 0_u64,
        v31: 0_i64,
        v32: 0_i32,
        v33: 0_i64,
        v34: 0_u32,
        v35: false,
        v36: 0_i64,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_u64,
        v45: 0_i8,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i8,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v56: 0_i64,
        v57: 0_u64,
        v58: 0_u64,
        v59: 0_i64,
        v60: 0_i32,
        v61: 0_i8,
        v62: 0_i64,
        v63: 0_i64,
        v64: 0_i8,
        v65: 0_i64,
        v66: 0_i64,
        v67: 0_i64,
        v68: 0_i64,
        v69: 0_i64,
        v7: 0_i64,
        v70: 0_u64,
        v71: 0_u64,
        v72: 0_i64,
        v73: 0_i32,
        v74: 0_i8,
        v75: 0_u64,
        v76: 0_i64,
        v77: false,
        v78: 0_u64,
        v79: 0_i64,
        v8: 0_i64,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u64,
        v86: 0_u64,
        v87: 0_i64,
        v88: 0_i32,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i64,
        v92: 0_i8,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_u64,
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
            0 => sub_6efc40_part0(&mut l, _pc),
            1 => sub_6efc40_part1(&mut l, _pc),
            2 => sub_6efc40_part2(&mut l, _pc),
            3 => sub_6efc40_part3(&mut l, _pc),
            4 => sub_6efc40_part4(&mut l, _pc),
            5 => sub_6efc40_part5(&mut l, _pc),
            6 => sub_6efc40_part6(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x8a96f0 | size=610B | source=crates/kr-data/src/fetch.rs:83
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_8a96f0(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> bool {
    let mut dest: i64 = 0_i64;
    let mut src: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i64 = 0_i64;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v16: i64 = 0_i64;
    let mut v17: i8 = 0_i8;
    let mut v19: i64 = 0_i64;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v22: i64 = 0_i64;
    let mut v24: i64 = 0_i64;
    let mut v25: i64 = 0_i64;
    let mut v26: i64 = 0_i64;
    let mut v28: i64 = 0_i64;
    let mut v8: i64 = 0_i64;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e7650 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e8d00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_75ed70 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v24 = 0_i64;
                _pc = if ((a1.wrapping_add(3880_i64)) == 0_i64) { 1 } else { 4 };
            }
            1 => {
                v9 = (a1.wrapping_add(8_i64));
                a4 = (a1.wrapping_add(16_i64));
                v10 = (a1.wrapping_add(32_i64));
                let _ = ((a1.wrapping_add(40_i64)), v9);
                let _ = ((a1.wrapping_add(48_i64)), a4);
                let _ = ((a1.wrapping_add(56_i64)), v10);
                v8 = (a1.wrapping_add(3872_i64));
                let _ = ((a1.wrapping_add(3872_i64)), 0_i64);
                _pc = 2;
            }
            2 => {
                let _ = ((a1.wrapping_add(64_i64)), v9);
                let _ = ((a1.wrapping_add(72_i64)), a4);
                let _ = ((a1.wrapping_add(80_i64)), v10);
                let _ = ((a1.wrapping_add(2208_i64)), 0_i64);
                _pc = 12;
            }
            3 => {
                _pc = 4;
            }
            4 => {
                _pc = if ((a1.wrapping_add(3880_i64)) != 3_i64) { 5 } else { 6 };
            }
            5 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 6;
            }
            6 => {
                v8 = (a1.wrapping_add(3872_i64));
                _pc = if ((a1.wrapping_add(3872_i64)) == 0_i64) { 7 } else { 9 };
            }
            7 => {
                v9 = (a1.wrapping_add(40_i64));
                a4 = (a1.wrapping_add(48_i64));
                v10 = (a1.wrapping_add(56_i64));
                _pc = 2;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if ((a1.wrapping_add(3872_i64)) != 3_i64) { 10 } else { 11 };
            }
            10 => {
                let _ = sub_1728f0(&[0_i64]);
                _pc = 11;
            }
            11 => {
                _pc = 12;
            }
            12 => {
                let _ = sub_6e7650(&[0_i64, (0_i64.wrapping_add(64_i64)), 0_i64, a4, a5, a6]);
                v11 = (v22.wrapping_add(0_i64));
                _pc = if ((v22.wrapping_add(0_i64)) == -1_i64) { 13 } else { 15 };
            }
            13 => {
                let _ = (v8, 3_i64);
                v17 = (3_i64 as i8);
                _pc = 47;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                v21 = (v22.wrapping_add(1_i64));
                v20 = (v22.wrapping_add(2_i64));
                v19 = (v22.wrapping_add(3_i64));
                let _ = memcpy(&[dest, src, ({ let _ = (0_i64, [dest]); 0_i64 })]);
                v12 = v25;
                v13 = v26;
                let _ = sub_6e8d00(&[(0_i64.wrapping_add(64_i64))]);
                v14 = 2_i64;
                _pc = if (v11 != 2_i64) { 16 } else { 19 };
            }
            16 => {
                _pc = if ((v12 != 0_i64) && (_InterlockedDecrement64(&[v12]) == 0_i64)) { 17 } else { 18 };
            }
            17 => {
                let _ = sub_a50490(&[0_i64, 0_i64]);
                _pc = 18;
            }
            18 => {
                let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
                v14 = v11;
                _pc = 19;
            }
            19 => {
                let _ = ((a1.wrapping_add(3872_i64)), 1_i64);
                v15 = (a1.wrapping_add(24_i64));
                _pc = if (_InterlockedCompareExchange8(&[(v15.wrapping_add(16_i64)), 1_i64, 0_i64]) != 0_i64) { 20 } else { 24 };
            }
            20 => {
                let _ = sub_209230(&[(0_i64.wrapping_add(16_i64))]);
                v16 = (v15.wrapping_add(24_i64));
                _pc = if (v16 == -1_i64) { 21 } else { 23 };
            }
            21 => {
                _pc = 34;
            }
            22 => {
                _pc = 23;
            }
            23 => {
                _pc = 28;
            }
            24 => {
                v16 = (v15.wrapping_add(24_i64));
                _pc = if (v16 == -1_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 34;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if (v16 == 2_i64) { 29 } else { 32 };
            }
            29 => {
                _pc = if ((v15.wrapping_add(32_i64)) != 0_i64) { 30 } else { 31 };
            }
            30 => {
                let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v15.wrapping_add(40_i64))]); 0_i64 })]);
                _pc = 31;
            }
            31 => {
                _pc = 33;
            }
            32 => {
                let _ = sub_6e6820(&[(0_i64.wrapping_add(24_i64))]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                let _ = ((v15.wrapping_add(24_i64)), v14);
                let _ = ((v15.wrapping_add(32_i64)), v21);
                let _ = ((v15.wrapping_add(40_i64)), v20);
                let _ = ((v15.wrapping_add(48_i64)), v19);
                let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(v15.wrapping_add(56_i64))]); 0_i64 }), 0_i64, 0_i64]);
                _pc = if ((_InterlockedExchangeAdd8(&[(v15.wrapping_add(16_i64)), 255_i64]) & 2_i64) == 0_i64) { 35 } else { 40 };
            }
            35 => {
                _pc = if (a1 == 0_i64) { 36 } else { 38 };
            }
            36 => {
                _pc = 44;
            }
            37 => {
                _pc = 38;
            }
            38 => {
                _pc = 42;
            }
            39 => {
                _pc = 40;
            }
            40 => {
                let _ = sub_208fc0(&[(0_i64.wrapping_add(16_i64))]);
                _pc = if (a1 != 0_i64) { 41 } else { 43 };
            }
            41 => {
                _pc = 42;
            }
            42 => {
                let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(8_i64))]); 0_i64 })]);
                _pc = 43;
            }
            43 => {
                _pc = 44;
            }
            44 => {
                v17 = (1_i64 as i8);
                _pc = if (_InterlockedDecrement64(&[(a1.wrapping_add(24_i64))]) == 0_i64) { 45 } else { 46 };
            }
            45 => {
                let _ = sub_75ed70(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(a1.wrapping_add(24_i64))]); 0_i64 })]);
                _pc = 46;
            }
            46 => {
                _pc = 47;
            }
            47 => {
                let _ = ((a1.wrapping_add(3880_i64)), (v17 as i64));
                return ((if (v11 == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            }
            48 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    false
}

// split-locals | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=368 | chunks=10
#[allow(dead_code)]
struct Locals6E7650 {
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
    a6: i64,
    dest: i64,
    ptr: i64,
    result: i8,
    src: i64,
    v10: i64,
    v100: i64,
    v101: i64,
    v102: i64,
    v103: i64,
    v104: i64,
    v105: i64,
    v106: i64,
    v107: i64,
    v108: i64,
    v109: i8,
    v11: i64,
    v110: i64,
    v111: i8,
    v112: i64,
    v113: i64,
    v114: i8,
    v115: i32,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i8,
    v12: i64,
    v120: i64,
    v121: i64,
    v122: bool,
    v123: i8,
    v124: i64,
    v125: i64,
    v126: i64,
    v127: i64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i128,
    v131: i64,
    v132: u64,
    v133: i64,
    v134: i64,
    v135: i128,
    v138: i64,
    v139: i64,
    v14: i64,
    v140: i64,
    v141: i64,
    v142: i64,
    v144: i64,
    v145: i64,
    v146: i64,
    v147: i64,
    v148: i64,
    v149: i64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v16: u64,
    v18: i128,
    v19: i128,
    v20: i64,
    v21: i64,
    v22: i128,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i8,
    v31: i64,
    v32: i8,
    v33: i64,
    v34: i64,
    v35: i64,
    v36: i8,
    v37: i64,
    v38: i64,
    v39: i64,
    v40: i8,
    v41: i64,
    v42: i64,
    v43: i64,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i64,
    v49: i32,
    v50: i8,
    v51: i8,
    v52: i8,
    v53: i64,
    v54: i32,
    v55: i32,
    v56: i64,
    v57: i64,
    v58: i64,
    v6: i64,
    v60: i64,
    v61: u64,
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
    v73: f64,
    v74: f64,
    v75: i64,
    v76: i64,
    v77: i64,
    v78: i8,
    v79: i64,
    v80: u64,
    v81: u64,
    v83: i64,
    v84: i64,
    v85: i128,
    v86: i128,
    v87: i64,
    v88: f64,
    v89: i64,
    v9: i64,
    v90: i64,
    v91: i128,
    v93: i32,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: u16,
    _ret: i8,
}

// split-helper 1/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part0(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let __int64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e9500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e96e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let void = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            let _ = ({ let _ = (void(&[0_i64]), [0_i64, 0_i64]); 0_i64 });
            let _ = ({ let _ = __int64(&[0_i64]); 0_i64 });
            l.v156 = 0_i64;
            l.v153 = 0_i64;
            l.v144 = 0_i64;
            l.v9 = l.a2;
            l.v124 = l.a1;
            l.v10 = (l.a2.wrapping_add(2144_i64));
            l.v125 = l.a2;
            return Some(match l.v10 {
                0_i64 => 2, /* unrecovered variant at 0x6e7650 */
                1_i64 => 354, /* unrecovered variant at 0x6e7650 */
                2_i64 => 356, /* unrecovered variant at 0x6e7650 */
                3_i64 => 358, /* unrecovered variant at 0x6e7650 */
                4_i64 => 363, /* unrecovered variant at 0x6e7650 */
                5_i64 => 365, /* unrecovered variant at 0x6e7650 */
                _ => 367, /* unrecovered default arm at 0x6e7650 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v6 = l.a2;
            l.v11 = (l.a2.wrapping_add(8_i64));
            l.v7 = (l.a2.wrapping_add(16_i64));
            let _ = ((l.a2.wrapping_add(24_i64)), l.v7);
            return Some(if (0_i64 != 0_i64) { 3 } else { 7 });
        }
        3 => {
            l.v147 = 0_i64;
            l.v139 = l.v147;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            l.v12 = (l.v9.wrapping_add(24_i64));
            return Some(if (l.v7 < 0_i64) { 4 } else { 6 });
        }
        4 => {
            return Some(17);
        }
        5 => {
            return Some(6);
        }
        6 => {
            return Some(11);
        }
        7 => {
            l.v12 = (l.a2.wrapping_add(24_i64));
            return Some(if (l.v7 < 0_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(17);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(11);
        }
        11 => {
            l.v139 = l.v12;
            l.v140 = 0_i64;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v9 = l.src;
            return Some(if (l.src != -1_i64) { 12 } else { 16 });
        }
        12 => {
            l.v7 = (l.ptr.wrapping_add(0_i64));
            l.v6 = (l.ptr.wrapping_add(1_i64));
            l.v13 = 2_i64;
            return Some(13);
        }
        13 => {
            l.v27 = l.v124;
            return Some(14);
        }
        14 => {
            let _ = (l.v27, l.v13);
            let _ = ((l.v27.wrapping_add(1_i64)), l.v9);
            let _ = ((l.v27.wrapping_add(2_i64)), l.v7);
            let _ = ((l.v27.wrapping_add(3_i64)), l.v6);
            let _ = memcpy(&[(0_i64.wrapping_add(4_i64)), 0_i64, 0_i64]);
            l.result = (1_i64 as i8);
            return Some(115);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (0_i64 != 0_i64) { 18 } else { 30 });
        }
        18 => {
            l.v139 = 0_i64;
            l.src = l.v139;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, l.a6, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 19 } else { 29 });
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(if ((0_i64.wrapping_add(1_i64)) != 0_i64) { 21 } else { 23 });
        }
        21 => {
            return Some(38);
        }
        22 => {
            return Some(23);
        }
        23 => {
            return Some(24);
        }
        24 => {
            l.v9 = l.v125;
            return Some(25);
        }
        25 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            l.src = (0_i64.wrapping_add(2_i64));
            let _ = sub_6e9500(&[0_i64]);
            return Some(if (l.v139 != -1_i64) { 26 } else { 27 });
        }
        26 => {
            let _ = sub_6e96e0(&[0_i64]);
            return Some(27);
        }
        27 => {
            l.v14 = 0_i64;
            return Some(70);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(34);
        }
        30 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(20);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(34);
        }
        34 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if ((0_i64.wrapping_add(1_i64)) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(24);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            l.v15 = l.v12;
            l.v16 = (sub_5891a0(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v7 = 0_i64;
            l.v18 = (_mm_cvtsi32_si128(&[((l.v16 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v19 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v18 as i64), (l.v18 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v20 = 0_i64;
            l.v9 = l.v125;
            return Some(39);
        }
        39 => {
            return Some(if true { 40 } else { 48 });
        }
        _ => None,
    }
}

// split-helper 2/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part1(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c986 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_1a28f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e9820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v21 = (0_i64 & (l.v16 as i64));
            l.v22 = (_mm_loadu_si128(&[(0_i64.wrapping_add(l.v21))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v22 as i64), (l.v19 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(48);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v22 as i64), -1_i64])]) != 0_i64) { 45 } else { 47 });
        }
        45 => {
            return Some(25);
        }
        46 => {
            return Some(47);
        }
        47 => {
            l.v16 = ((l.v20.wrapping_add((l.v21.wrapping_add(16_i64)))) as u64);
            l.v20 = (l.v20 as i64).wrapping_add(16_i64);
            return Some(39);
        }
        48 => {
            return Some(49);
        }
        49 => {
            return Some(if true { 50 } else { 57 });
        }
        50 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v24 = (-2088_i64.wrapping_mul((0_i64 & (l.v21.wrapping_add(0_i64)))));
            return Some(if (l.v15 == (0_i64.wrapping_add((l.v24.wrapping_sub(2088_i64))))) { 51 } else { 53 });
        }
        51 => {
            return Some(57);
        }
        52 => {
            return Some(53);
        }
        53 => {
            let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
            let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 0_i64) { 54 } else { 56 });
        }
        54 => {
            return Some(44);
        }
        55 => {
            return Some(56);
        }
        56 => {
            return Some(49);
        }
        57 => {
            l.v7 = (0_i64.wrapping_add(l.v24));
            return Some(if ((0_i64.wrapping_add((l.v24.wrapping_sub(2080_i64)))) != 2_i64) { 58 } else { 62 });
        }
        58 => {
            let _ = sub_6e9820(&[0_i64, (0_i64.wrapping_add(-130_i64)), 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v13 = (l.v151.wrapping_add(0_i64));
            l.v9 = (l.v151.wrapping_add(1_i64));
            l.v7 = (l.v151.wrapping_add(2_i64));
            l.v6 = (l.v151.wrapping_add(3_i64));
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 59 } else { 60 });
        }
        59 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(60);
        }
        60 => {
            return Some(13);
        }
        61 => {
            return Some(62);
        }
        62 => {
            l.v25 = malloc(&[0_i64]);
            return Some(if (l.v25 == 0_i64) { 63 } else { 64 });
        }
        63 => {
            let _ = sub_16c986(&[0_i64, 0_i64]);
            return Some(64);
        }
        64 => {
            l.v14 = l.v25;
            let _ = (l.v25, 1_i64);
            let _ = ((l.v25.wrapping_add(1_i64)), 1_i64);
            let _ = ((l.v25.wrapping_add(2_i64)), -1_i64);
            let _ = ((l.v25.wrapping_add(2096_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(263_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(2120_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(266_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(2144_i64)), 0_i64);
            let _ = ((l.v25.wrapping_add(2152_i64)), 0_i64);
            return Some(if (_InterlockedIncrement64(&[l.v25]) <= 0_i64) { 65 } else { 67 });
        }
        65 => {
            return Some(112);
        }
        66 => {
            return Some(67);
        }
        67 => {
            l.v26 = ((l.v7.wrapping_add(-129_i64)).wrapping_add(1_i64));
            return Some(if (l.v26 == ((l.v7.wrapping_add(-130_i64)).wrapping_add(1_i64))) { 68 } else { 69 });
        }
        68 => {
            let _ = sub_1a28f0(&[((0_i64.wrapping_add(-130_i64)).wrapping_add(1_i64))]);
            return Some(69);
        }
        69 => {
            let _ = ((((l.v7.wrapping_add(-129_i64)).wrapping_add(0_i64)).wrapping_add((8_i64.wrapping_mul(l.v26)))), l.v14);
            let _ = (((l.v7.wrapping_add(-129_i64)).wrapping_add(1_i64)), (l.v26.wrapping_add(1_i64)));
            l.v9 = l.v125;
            return Some(70);
        }
        70 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 71 } else { 118 });
        }
        71 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if (l.v14 != 0_i64) { 72 } else { 117 });
        }
        72 => {
            return Some(73);
        }
        73 => {
            let _ = ((l.v9.wrapping_add(2152_i64)), l.v14);
            return Some(if ((l.v14.wrapping_add(2152_i64)) == 0_i64) { 74 } else { 84 });
        }
        74 => {
            return Some(75);
        }
        75 => {
            l.v28 = ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.a3.wrapping_add(8_i64))]); 0_i64 });
            l.v30 = ((l.v14.wrapping_add(2120_i64)) as i8);
            let _ = ((l.v14.wrapping_add(2120_i64)), 1_i64);
            return Some(if ((l.v30 as i64) != 0_i64) { 76 } else { 77 });
        }
        76 => {
            // (*(void (__fastcall **)(__m128i *))(v28 + 24))(a1: v29);
            return Some(83);
        }
        77 => {
            l.v31 = (l.v14.wrapping_add(263_i64));
            return Some(if (l.v31 != 0_i64) { 78 } else { 79 });
        }
        78 => {
            l.v6 = l.v28;
            l.v7 = l.v29;
            let _ = (0_i64.wrapping_add(264_i64));
            l.v29 = l.v7;
            l.v28 = l.v6;
            return Some(79);
        }
        79 => {
            let _ = ((l.v14.wrapping_add(263_i64)), l.v28);
            let _ = ((l.v14.wrapping_add(264_i64)), l.v29);
            let _ = ((l.v14.wrapping_add(2120_i64)), 0_i64);
            return Some(if ((l.v14.wrapping_add(2152_i64)) == 0_i64) { 80 } else { 82 });
        }
        _ => None,
    }
}

// split-helper 3/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part2(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_a503f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(114);
        }
        81 => {
            return Some(82);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v32 = ((l.v14.wrapping_add(2096_i64)) as i8);
            let _ = ((l.v14.wrapping_add(2096_i64)), 1_i64);
            return Some(if ((l.v32 as i64) != 0_i64) { 86 } else { 89 });
        }
        86 => {
            return Some(87);
        }
        87 => {
            l.v13 = -1_i64;
            return Some(94);
        }
        88 => {
            return Some(89);
        }
        89 => {
            l.v13 = (l.v14.wrapping_add(2_i64));
            let _ = ((l.v14.wrapping_add(2_i64)), -1_i64);
            return Some(if (l.v13 == -1_i64) { 90 } else { 92 });
        }
        90 => {
            let _ = ((l.v14.wrapping_add(2096_i64)), 0_i64);
            return Some(87);
        }
        91 => {
            return Some(92);
        }
        92 => {
            l.v9 = (l.v14.wrapping_add(3_i64));
            l.v7 = (l.v14.wrapping_add(4_i64));
            l.v6 = (l.v14.wrapping_add(5_i64));
            let _ = memcpy(&[0_i64, (0_i64.wrapping_add(6_i64)), 0_i64]);
            let _ = ((l.v14.wrapping_add(2096_i64)), 0_i64);
            return Some(if (l.v13 != -2_i64) { 93 } else { 113 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            let _ = memcpy(&[l.dest, l.src, 0_i64]);
            l.v35 = (l.v125.wrapping_add(2152_i64));
            let _ = ((l.v35.wrapping_add(2152_i64)), 1_i64);
            l.v36 = ((l.v35.wrapping_add(2120_i64)) as i8);
            let _ = ((l.v35.wrapping_add(2120_i64)), 1_i64);
            return Some(if ((l.v36 as i64) == 0_i64) { 95 } else { 98 });
        }
        95 => {
            l.v37 = (l.v35.wrapping_add(2104_i64));
            l.v38 = (l.v35.wrapping_add(2112_i64));
            let _ = ((l.v35.wrapping_add(2104_i64)), 0_i64);
            l.v39 = (l.v35.wrapping_add(2120_i64));
            let _ = ((l.v35.wrapping_add(2120_i64)), 0_i64);
            return Some(if (l.v37 != 0_i64) { 96 } else { 97 });
        }
        96 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(97);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.v40 = ((l.v35.wrapping_add(2144_i64)) as i8);
            let _ = ((l.v35.wrapping_add(2144_i64)), 1_i64);
            return Some(if ((l.v40 as i64) == 0_i64) { 99 } else { 102 });
        }
        99 => {
            l.v41 = (l.v35.wrapping_add(2128_i64));
            l.v42 = (l.v35.wrapping_add(2136_i64));
            let _ = ((l.v35.wrapping_add(2128_i64)), 0_i64);
            l.v43 = (l.v35.wrapping_add(2144_i64));
            let _ = ((l.v35.wrapping_add(2144_i64)), 0_i64);
            return Some(if (l.v41 != 0_i64) { 100 } else { 101 });
        }
        100 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(101);
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if (_InterlockedDecrement64(&[(l.v125.wrapping_add(2152_i64))]) == 0_i64) { 103 } else { 104 });
        }
        103 => {
            let _ = sub_a503f0(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v125.wrapping_add(2152_i64))]); 0_i64 })]);
            return Some(104);
        }
        104 => {
            return Some(if (l.v13 != -1_i64) { 105 } else { 108 });
        }
        105 => {
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(106);
        }
        106 => {
            l.v27 = l.v124;
            return Some(14);
        }
        107 => {
            return Some(108);
        }
        108 => {
            l.v9 = 18_i64;
            l.v45 = malloc(&[0_i64]);
            return Some(if (l.v45 != 0_i64) { 109 } else { 111 });
        }
        109 => {
            l.v7 = l.v45;
            let _ = (l.v45, _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v45.wrapping_add(1_i64)).wrapping_add(0_i64)), 25701_i64);
            l.v13 = 2_i64;
            l.v6 = 18_i64;
            return Some(106);
        }
        110 => {
            return Some(111);
        }
        111 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(112);
        }
        112 => {
            let _ = BUG(&[]);
            return Some(113);
        }
        113 => {
            return Some(114);
        }
        114 => {
            let _ = (l.v124, -1_i64);
            l.result = (3_i64 as i8);
            return Some(115);
        }
        115 => {
            l.v9 = l.v125;
            return Some(352);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(122);
        }
        118 => {
            return Some(if (l.v14 != 0_i64) { 119 } else { 121 });
        }
        119 => {
            return Some(73);
        }
        _ => None,
    }
}

// split-helper 4/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part3(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e93b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6efc40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            l.v46 = (l.v9.wrapping_add(24_i64));
            let _ = ((l.v9.wrapping_add(32_i64)), l.v46);
            l.v147 = l.v46;
            return Some(123);
        }
        123 => {
            return Some(if (l.v11 != 0_i64) { 124 } else { 140 });
        }
        124 => {
            l.v47 = l.v11;
            l.v48 = (l.v11.wrapping_add(l.v6));
            l.v49 = ((l.v48.wrapping_sub(1_i64)) as i32);
            return Some(if ((l.v49 as i64) >= 0_i64) { 125 } else { 129 });
        }
        125 => {
            l.v11 = (l.v48.wrapping_add(((l.v6.wrapping_neg()).wrapping_sub(1_i64))));
            return Some(if ((l.v49 as i64) != 47_i64) { 126 } else { 128 });
        }
        126 => {
            return Some(141);
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(139);
        }
        129 => {
            l.v50 = ((l.v48.wrapping_sub(2_i64)) as i8);
            return Some(if ((l.v50 as i64) >= -64_i64) { 130 } else { 131 });
        }
        130 => {
            l.v53 = (l.v48.wrapping_sub(2_i64));
            l.v55 = (((l.v50 as i64) & 31_i64) as i32);
            return Some(135);
        }
        131 => {
            l.v51 = ((l.v48.wrapping_sub(3_i64)) as i8);
            return Some(if ((l.v51 as i64) >= -64_i64) { 132 } else { 133 });
        }
        132 => {
            l.v53 = (l.v48.wrapping_sub(3_i64));
            l.v54 = (((l.v51 as i64) & 15_i64) as i32);
            return Some(134);
        }
        133 => {
            l.v52 = ((l.v48.wrapping_sub(4_i64)) as i8);
            l.v53 = (l.v48.wrapping_sub(4_i64));
            l.v54 = (((((l.v52 as i64) & 7_i64).wrapping_shl((6_i64 as u32))) | ((l.v51 as i64) & 63_i64)) as i32);
            return Some(134);
        }
        134 => {
            l.v55 = ((((l.v54 as i64).wrapping_shl((6_i64 as u32))) | ((l.v50 as i64) & 63_i64)) as i32);
            return Some(135);
        }
        135 => {
            l.v11 = (l.v53.wrapping_add((l.v6.wrapping_neg())));
            return Some(if ((((l.v55 as i64).wrapping_shl((6_i64 as u32))) | ((l.v49 as i64) & 63_i64)) != 47_i64) { 136 } else { 138 });
        }
        136 => {
            return Some(141);
        }
        137 => {
            return Some(138);
        }
        138 => {
            return Some(139);
        }
        139 => {
            return Some(123);
        }
        140 => {
            l.v47 = 0_i64;
            return Some(141);
        }
        141 => {
            l.v139 = l.v6;
            l.v140 = l.v47;
            l.src = l.v139;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v147);
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = sub_30d440(&[(0_i64.wrapping_add(40_i64)), 0_i64, 0_i64]);
            let _ = ((l.v9.wrapping_add(2152_i64)), _mm_loadu_si128(&[(l.v9.wrapping_add(48_i64))]));
            let _ = ((l.v9.wrapping_add(3800_i64)), 0_i64);
            return Some(142);
        }
        142 => {
            let _ = sub_6efc40(&[0_i64, (0_i64.wrapping_add(2152_i64)), l.a3]);
            return Some(if ((l.v155.wrapping_add(0_i64)) == -1_i64) { 143 } else { 144 });
        }
        143 => {
            let _ = (l.v124, -1_i64);
            l.result = (4_i64 as i8);
            return Some(351);
        }
        144 => {
            l.v56 = (l.v9.wrapping_add(64_i64));
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v9.wrapping_add(64_i64))]); 0_i64 }), 0_i64, 0_i64]);
            return Some(if ((l.v9.wrapping_add(3800_i64)) == 3_i64) { 145 } else { 146 });
        }
        145 => {
            let _ = sub_6e93b0(&[(0_i64.wrapping_add(2184_i64))]);
            return Some(146);
        }
        146 => {
            l.v13 = l.v56;
            return Some(if (l.v56 != 2_i64) { 147 } else { 152 });
        }
        147 => {
            let _ = qmemcpy(&[l.v131, (l.v9.wrapping_add(72_i64)), 0_i64]);
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v9.wrapping_add(96_i64))]); 0_i64 }), ({ let _ = (0_i64, [l.v154]); 0_i64 })]);
            return Some(if ((l.v9.wrapping_add(64_i64)) != 2_i64) { 148 } else { 150 });
        }
        148 => {
            return Some(158);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(346);
        }
        151 => {
            return Some(152);
        }
        152 => {
            let _ = ((l.v9.wrapping_add(2152_i64)), _mm_loadu_si128(&[(l.v9.wrapping_add(48_i64))]));
            let _ = ((l.v9.wrapping_add(3800_i64)), 0_i64);
            return Some(153);
        }
        153 => {
            let _ = sub_6efc40(&[0_i64, (0_i64.wrapping_add(2152_i64)), l.a3]);
            l.v13 = l.src;
            return Some(if (l.src != -1_i64) { 154 } else { 350 });
        }
        154 => {
            let _ = qmemcpy(&[l.v131, l.ptr, 0_i64]);
            let _ = memcpy(&[0_i64, 0_i64, ({ let _ = (0_i64, [l.v154]); 0_i64 })]);
            return Some(if ((l.v9.wrapping_add(3800_i64)) == 3_i64) { 155 } else { 156 });
        }
        155 => {
            let _ = sub_6e93b0(&[(0_i64.wrapping_add(2184_i64))]);
            return Some(156);
        }
        156 => {
            return Some(if ((l.v9.wrapping_add(64_i64)) != 2_i64) { 157 } else { 345 });
        }
        157 => {
            return Some(158);
        }
        158 => {
            l.v58 = (l.v9.wrapping_add(24_i64));
            return Some(if (l.v13 != 2_i64) { 159 } else { 161 });
        }
        159 => {
            l.v147 = l.v13;
            let _ = (l.v148, _mm_load_si128(&[l.v131]));
            let _ = ((l.v148.wrapping_add(16_i64)), (l.v131.wrapping_add(2_i64)));
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(197);
        }
        _ => None,
    }
}

// split-helper 5/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part4(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1835770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1847e60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_35c100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_9e0100 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2a220 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a592c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a59460 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            return Some(161);
        }
        161 => {
            l.v134 = (l.v131.wrapping_add(2_i64));
            let _ = (l.v133, _mm_load_si128(&[l.v131]));
            return Some(if (0_i64 >= 2_i64) { 162 } else { 167 });
        }
        162 => {
            l.v139 = (l.v9.wrapping_add(24_i64));
            l.v140 = 0_i64;
            let _ = ((l.v141.wrapping_add(0_i64)), l.v133);
            let _ = ((l.v141.wrapping_add(1_i64)), 0_i64);
            let _ = ((l.v138.wrapping_add(2_i64)), 2_i64);
            let _ = ((l.v138.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v138.wrapping_add(4_i64)), 14_i64);
            let _ = ((l.v138.wrapping_add(6_i64)), 0_i64);
            let _ = ((l.v138.wrapping_add(7_i64)), l.v139);
            l.src = 0_i64;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), (0_i64.wrapping_add(5_i64)));
            let _ = ((l.ptr.wrapping_add(2_i64)), 0_i64);
            let _ = ((l.v138.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v138.wrapping_add(1_i64)), 27_i64);
            let _ = ((l.v138.wrapping_add(5_i64)), 579820584961_i64);
            let _ = (0_i64, 0_i64);
            return Some(if (0_i64 == 2_i64) { 163 } else { 164 });
        }
        163 => {
            let _ = (0_i64, 0_i64);
            return Some(164);
        }
        164 => {
            l.v60 = 0_i64;
            return Some(if (0_i64 == 2_i64) { 165 } else { 166 });
        }
        165 => {
            l.v60 = 0_i64;
            return Some(166);
        }
        166 => {
            let _ = ({ let _ = ((0_i64.wrapping_add(4_i64)), [0_i64, 0_i64]); 0_i64 });
            return Some(167);
        }
        167 => {
            l.v61 = (l.v58 as u64);
            l.v132 = (l.v58 as u64);
            return Some(if (0_i64 != 0_i64) { 168 } else { 339 });
        }
        168 => {
            l.v139 = 0_i64;
            l.src = l.v139;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v61 as i64) < 0_i64) { 169 } else { 338 });
        }
        169 => {
            return Some(170);
        }
        170 => {
            l.v126 = (l.v9.wrapping_add(24_i64));
            l.v130 = ((0_i64.wrapping_add(((72_i64.wrapping_mul((l.v61 as i64))).wrapping_add(32_i64)))) as i128);
            let _ = sub_a592c0(&[0_i64]);
            l.v62 = l.v140;
            l.v63 = (l.v141.wrapping_add(0_i64));
            l.v135 = (_mm_load_si128(&[(l.v130 as i64)]) as i128);
            l.v147 = (l.v135 as i64);
            let _ = (l.v148, 0_i64);
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v64 = (l.ptr.wrapping_add(0_i64));
            let _ = sub_1835770(&[0_i64, 0_i64, 0_i64, (0_i64.wrapping_add(0_i64)), (0_i64.wrapping_add(1_i64))]);
            return Some(if (l.src != 0_i64) { 171 } else { 172 });
        }
        171 => {
            let _ = free(&[0_i64]);
            return Some(172);
        }
        172 => {
            l.v65 = l.v148;
            let _ = sub_1847e60(&[0_i64, 0_i64, (0_i64.wrapping_add(8_i64))]);
            return Some(if (l.v147 != 0_i64) { 173 } else { 174 });
        }
        173 => {
            let _ = free(&[0_i64]);
            return Some(174);
        }
        174 => {
            return Some(if (l.v139 != 0_i64) { 175 } else { 176 });
        }
        175 => {
            let _ = free(&[0_i64]);
            return Some(176);
        }
        176 => {
            l.v66 = l.v127;
            l.v67 = l.v128;
            return Some(if (l.v127 == -1_i64) { 177 } else { 183 });
        }
        177 => {
            l.v147 = l.v128;
            l.v139 = 0_i64;
            l.v140 = (0_i64.wrapping_add(1_i64));
            let _ = ((l.v141.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.ptr.wrapping_add(1_i64)), 1610612768_i64);
            l.src = l.v139;
            let _ = ((l.ptr.wrapping_add(0_i64)), 0_i64);
            return Some(if (sub_35c100(&[0_i64, 0_i64]) == 0_i64) { 178 } else { 182 });
        }
        178 => {
            l.v75 = l.v139;
            l.v76 = l.v140;
            l.v77 = (l.v141.wrapping_add(0_i64));
            l.v71 = ((l.v67 & 3_i64).wrapping_sub(2_i64));
            l.v58 = l.v126;
            return Some(if ((l.v71 >= 2_i64) && ((l.v67 & 3_i64) != 0_i64)) { 179 } else { 180 });
        }
        179 => {
            let _ = (0_i64.wrapping_sub(1_i64));
            return Some(180);
        }
        180 => {
            return Some(193);
        }
        181 => {
            return Some(182);
        }
        182 => {
            return Some(337);
        }
        183 => {
            l.src = l.v128;
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v129);
            let _ = ((l.ptr.wrapping_add(1_i64)), 0_i64);
            let _ = sub_a59460(&[0_i64, 0_i64]);
            return Some(if (l.v139 == 255_i64) { 184 } else { 185 });
        }
        184 => {
            l.v69 = l.v140;
            return Some(323);
        }
        185 => {
            l.v147 = (((l.v147 as u32) as i64) | ((((l.v139 as u64) >> 32) as i64).wrapping_shl(32)));
            let _ = ((l.v147.wrapping_add(1_i64)), (l.v139.wrapping_add(1_i64)));
            let _ = ((l.v148.wrapping_add(8_i64)), _mm_loadu_si128(&[l.v141]));
            l.v147 = (((((l.v147 as i64) >> 8) << 8) | ((l.v139 as u8) as i64)));
            let _ = (l.v148, l.v140);
            let _ = sub_a2a220(&[0_i64, 0_i64]);
            let _ = sub_9e0100(&[0_i64]);
            l.v68 = l.src;
            return Some(if (l.src != (0_i64.wrapping_add(2_i64))) { 186 } else { 322 });
        }
        186 => {
            l.v75 = (l.ptr.wrapping_add(0_i64));
            l.v76 = (l.ptr.wrapping_add(1_i64));
            l.v77 = (l.ptr.wrapping_add(2_i64));
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(187);
        }
        187 => {
            return Some(if (l.v66 != 0_i64) { 188 } else { 189 });
        }
        188 => {
            let _ = free(&[0_i64]);
            return Some(189);
        }
        189 => {
            return Some(if (l.v68 != 2_i64) { 190 } else { 192 });
        }
        190 => {
            l.v147 = l.v68;
            let _ = (l.v148, l.v75);
            let _ = ((l.v148.wrapping_add(8_i64)), l.v76);
            let _ = ((l.v148.wrapping_add(16_i64)), l.v77);
            let _ = memcpy(&[0_i64, 0_i64, ({ let _ = (0_i64, [l.v149]); 0_i64 })]);
            l.v150 = 0_i64;
            l.v13 = l.v68;
            l.v58 = l.v126;
            return Some(194);
        }
        191 => {
            return Some(192);
        }
        192 => {
            l.v58 = l.v126;
            return Some(193);
        }
        193 => {
            let _ = (l.v148, l.v75);
            let _ = ((l.v148.wrapping_add(8_i64)), l.v76);
            let _ = ((l.v148.wrapping_add(16_i64)), l.v77);
            l.v147 = (0_i64.wrapping_add(2_i64));
            l.v13 = 2_i64;
            return Some(194);
        }
        194 => {
            return Some(if ((l.v133.wrapping_add(0_i64)) != 0_i64) { 195 } else { 196 });
        }
        195 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(196);
        }
        196 => {
            return Some(197);
        }
        197 => {
            return Some(if (0_i64 != 0_i64) { 198 } else { 206 });
        }
        198 => {
            l.v139 = 0_i64;
            l.src = l.v139;
            let _ = sub_225270(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            l.v71 = (((((l.v71 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 199 } else { 205 });
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part5(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            return Some(if (l.v13 == 2_i64) { 201 } else { 203 });
        }
        201 => {
            return Some(212);
        }
        202 => {
            return Some(203);
        }
        203 => {
            return Some(320);
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(210);
        }
        206 => {
            l.v71 = (((((l.v71 as i64) >> 8) << 8) | ((1_i64 as u8) as i64)));
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 207 } else { 209 });
        }
        207 => {
            return Some(200);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(210);
        }
        210 => {
            let _ = sub_209230(&[0_i64]);
            return Some(if (l.v13 == 2_i64) { 211 } else { 319 });
        }
        211 => {
            return Some(212);
        }
        212 => {
            l.v80 = (l.v58 as u64);
            l.v81 = (sub_5891a0(&[0_i64, 0_i64, 0_i64]) as u64);
            l.v83 = 0_i64;
            l.v84 = 0_i64;
            l.v85 = (_mm_cvtsi32_si128(&[((l.v81 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v86 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v85 as i64), (l.v85 as i64)]), 0_i64]), 68_i64]) as i128);
            l.v87 = 0_i64;
            l.v88 = (0_i64 as f64);
            l.v89 = -1_i64;
            return Some(213);
        }
        213 => {
            return Some(if true { 214 } else { 222 });
        }
        214 => {
            l.v90 = (0_i64 & (l.v81 as i64));
            l.v91 = (_mm_loadu_si128(&[(0_i64.wrapping_add(l.v90))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v91 as i64), (l.v86 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 215 } else { 217 });
        }
        215 => {
            return Some(222);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v91 as i64), -1_i64])]) != 0_i64) { 219 } else { 221 });
        }
        219 => {
            return Some(235);
        }
        220 => {
            return Some(221);
        }
        221 => {
            l.v81 = ((l.v87.wrapping_add((l.v90.wrapping_add(16_i64)))) as u64);
            l.v87 = (l.v87 as i64).wrapping_add(16_i64);
            return Some(213);
        }
        222 => {
            return Some(223);
        }
        223 => {
            return Some(if true { 224 } else { 231 });
        }
        224 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (0_i64 & (l.v90.wrapping_add(0_i64))));
            return Some(if ((l.v80 as i64) == (0_i64.wrapping_sub(((261_i64.wrapping_mul(0_i64)).wrapping_sub(261_i64))))) { 225 } else { 227 });
        }
        225 => {
            return Some(231);
        }
        226 => {
            return Some(227);
        }
        227 => {
            l.v93 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v93 = ((((((l.v93 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v93 as i64));
            return Some(if ((l.v93 as i64) == 0_i64) { 228 } else { 230 });
        }
        228 => {
            return Some(218);
        }
        229 => {
            return Some(230);
        }
        230 => {
            return Some(223);
        }
        231 => {
            l.v94 = (0_i64.wrapping_sub((2088_i64.wrapping_mul(0_i64))));
            l.v95 = (8622616003802932173_i64.wrapping_mul(((2088_i64.wrapping_mul(0_i64)).wrapping_shr((3_i64 as u32)))));
            l.v96 = (0_i64 & (l.v95.wrapping_sub(16_i64)));
            l.v88 = (0_i64 as f64);
            l.v83 = _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(0_i64.wrapping_add(l.v96))]), -1_i64])]);
            l.v86 = (_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(0_i64.wrapping_add(l.v95))]), -1_i64]) as i128);
            let _ = _BitScanReverse(&[(l.v97 as i64), l.v83]);
            let _ = (0_i64, (_mm_movemask_epi8(&[(l.v86 as i64)]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v83 = (((((l.v83 as i64) >> 8) << 8) | ((128_i64 as u8) as i64)));
            return Some(if ((((l.v97 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 232 } else { 233 });
        }
        232 => {
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v83 = (((((l.v83 as i64) >> 8) << 8) | ((-1_i64 as u8) as i64)));
            return Some(233);
        }
        233 => {
            let _ = ((0_i64.wrapping_add(l.v95)), l.v83);
            let _ = ((l.v84.wrapping_add((l.v96.wrapping_add(16_i64)))), l.v83);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_neg()).wrapping_neg());
            l.v89 = (l.v94.wrapping_sub(260_i64));
            return Some(if (l.v89 != -1_i64) { 234 } else { 237 });
        }
        234 => {
            let _ = memcpy(&[0_i64, (0_i64.wrapping_sub(2072_i64)), 0_i64]);
            return Some(235);
        }
        235 => {
            l.v139 = l.v89;
            return Some(238);
        }
        236 => {
            return Some(237);
        }
        237 => {
            l.v89 = -1_i64;
            l.v139 = -1_i64;
            return Some(238);
        }
        238 => {
            l.v122 = (1_i64 != 0_i64);
            l.v100 = 0_i64;
            return Some(if (l.v89 != -1_i64) { 239 } else { 243 });
        }
        239 => {
            return Some(if (l.v89 == 2_i64) { 240 } else { 242 });
        }
        _ => None,
    }
}

// split-helper 7/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part6(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1728f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e96e0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e9820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            l.v100 = (l.v141.wrapping_add(0_i64));
            l.v101 = (l.v141.wrapping_add(1_i64));
            l.v122 = ((if (l.v140 == 0_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            return Some(244);
        }
        241 => {
            return Some(242);
        }
        242 => {
            let _ = sub_6e96e0(&[0_i64]);
            return Some(243);
        }
        243 => {
            l.v101 = 0_i64;
            return Some(244);
        }
        244 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 245 } else { 249 });
        }
        245 => {
            let _ = sub_208fc0(&[0_i64]);
            return Some(if (l.v101 != 0_i64) { 246 } else { 248 });
        }
        246 => {
            return Some(251);
        }
        247 => {
            return Some(248);
        }
        248 => {
            return Some(313);
        }
        249 => {
            return Some(if (l.v101 != 0_i64) { 250 } else { 312 });
        }
        250 => {
            return Some(251);
        }
        251 => {
            l.v102 = (8_i64.wrapping_mul(l.v101));
            l.v103 = 0_i64;
            l.v126 = l.v102;
            return Some(252);
        }
        252 => {
            l.v104 = (l.v100.wrapping_add(l.v103));
            return Some(if (l.v13 == 2_i64) { 253 } else { 264 });
        }
        253 => {
            let _ = (((l.v130 as i64).wrapping_add(0_i64)), l.v103);
            l.v105 = (l.v148.wrapping_add(16_i64));
            return Some(if ((l.v148.wrapping_add(16_i64)) != 0_i64) { 254 } else { 258 });
        }
        254 => {
            l.v106 = (l.v148.wrapping_add(8_i64));
            l.v107 = malloc(&[(0_i64.wrapping_add(16_i64))]);
            return Some(if (l.v107 == 0_i64) { 255 } else { 257 });
        }
        255 => {
            let _ = sub_16c973(&[0_i64, 0_i64]);
            return Some(256);
        }
        256 => {
            let _ = sub_1728f0(&[0_i64]);
            return Some(257);
        }
        257 => {
            l.v108 = l.v107;
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            l.v13 = 2_i64;
            l.v102 = l.v126;
            return Some(259);
        }
        258 => {
            l.v108 = (0_i64.wrapping_add(1_i64));
            return Some(259);
        }
        259 => {
            let _ = ((l.ptr.wrapping_add(0_i64)), l.v105);
            let _ = ((l.ptr.wrapping_add(1_i64)), l.v108);
            let _ = ((l.ptr.wrapping_add(2_i64)), l.v105);
            l.src = (0_i64.wrapping_add(2_i64));
            l.v103 = ((l.v130 as i64).wrapping_add(0_i64));
            return Some(if ((l.v104.wrapping_add(2152_i64)) != 0_i64) { 260 } else { 263 });
        }
        260 => {
            return Some(261);
        }
        261 => {
            let _ = memcpy(&[0_i64, l.src, 0_i64]);
            return Some(280);
        }
        262 => {
            return Some(263);
        }
        263 => {
            return Some(268);
        }
        264 => {
            let _ = sub_6e9820(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v104.wrapping_add(2152_i64)) != 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(261);
        }
        266 => {
            return Some(267);
        }
        267 => {
            return Some(268);
        }
        268 => {
            l.v109 = ((l.v104.wrapping_add(2096_i64)) as i8);
            let _ = ((l.v104.wrapping_add(2096_i64)), 1_i64);
            return Some(if ((l.v109 as i64) != 0_i64) { 269 } else { 271 });
        }
        269 => {
            return Some(261);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v118 = (l.v104.wrapping_add(16_i64));
            return Some(if ((l.v104.wrapping_add(16_i64)) != -1_i64) { 272 } else { 273 });
        }
        272 => {
            let _ = sub_172620(&[0_i64, 0_i64, 0_i64]);
            return Some(273);
        }
        273 => {
            let _ = memcpy(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v104.wrapping_add(16_i64))]); 0_i64 }), l.src, 0_i64]);
            let _ = ((l.v104.wrapping_add(2096_i64)), 0_i64);
            return Some(if (((l.v104.wrapping_add(2152_i64)) != 0_i64) && ({ let _ = ({ l.v119 = ((l.v104.wrapping_add(2096_i64)) as i8); (l.v119 as i64) }); ({ let _ = ({ let _ = (l.v104.wrapping_add(2096_i64)); 1_i64 }); ((l.v119 as i64) == 0_i64) }) })) { 274 } else { 278 });
        }
        274 => {
            let _ = (((l.v130 as i64).wrapping_add(0_i64)), l.v103);
            l.v120 = l.v118;
            let _ = (l.v118, -1_i64);
            return Some(if (l.v120 == -1_i64) { 275 } else { 276 });
        }
        275 => {
            let _ = ((l.v104.wrapping_add(2096_i64)), 0_i64);
            l.v103 = ((l.v130 as i64).wrapping_add(0_i64));
            l.v139 = -1_i64;
            return Some(277);
        }
        276 => {
            let _ = memcpy(&[0_i64, ({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v104.wrapping_add(24_i64))]); 0_i64 }), 0_i64]);
            l.v139 = l.v120;
            let _ = ((l.v104.wrapping_add(2096_i64)), 0_i64);
            l.v103 = ((l.v130 as i64).wrapping_add(0_i64));
            return Some(277);
        }
        277 => {
            return Some(279);
        }
        278 => {
            l.v139 = -1_i64;
            return Some(279);
        }
        279 => {
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part7(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a503f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        280 => {
            let _ = ((l.v104.wrapping_add(2152_i64)), 1_i64);
            l.v111 = ((l.v104.wrapping_add(2120_i64)) as i8);
            let _ = ((l.v104.wrapping_add(2120_i64)), 1_i64);
            return Some(if ((l.v111 as i64) == 0_i64) { 281 } else { 284 });
        }
        281 => {
            l.v112 = (l.v104.wrapping_add(2104_i64));
            l.v113 = (l.v104.wrapping_add(2112_i64));
            let _ = ((l.v104.wrapping_add(2104_i64)), 0_i64);
            l.v84 = (l.v104.wrapping_add(2120_i64));
            let _ = ((l.v104.wrapping_add(2120_i64)), 0_i64);
            return Some(if (l.v112 != 0_i64) { 282 } else { 283 });
        }
        282 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(283);
        }
        283 => {
            return Some(284);
        }
        284 => {
            l.v114 = ((l.v104.wrapping_add(2144_i64)) as i8);
            let _ = ((l.v104.wrapping_add(2144_i64)), 1_i64);
            return Some(if ((l.v114 as i64) != 0_i64) { 285 } else { 289 });
        }
        285 => {
            return Some(if (_InterlockedDecrement64(&[l.v104]) == 0_i64) { 286 } else { 288 });
        }
        286 => {
            return Some(293);
        }
        287 => {
            return Some(288);
        }
        288 => {
            return Some(299);
        }
        289 => {
            l.v116 = (l.v104.wrapping_add(2128_i64));
            l.v117 = (l.v104.wrapping_add(2136_i64));
            let _ = ((l.v104.wrapping_add(2128_i64)), 0_i64);
            return Some(if (l.v116 != 0_i64) { 290 } else { 291 });
        }
        290 => {
            let _ = ({ let _ = 0_i64; ({ let _ = 0_i64; ({ let _ = 0_i64; 0_i64 }) }) });
            return Some(291);
        }
        291 => {
            let _ = ((l.v104.wrapping_add(2144_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[l.v104]) == 0_i64) { 292 } else { 298 });
        }
        292 => {
            return Some(293);
        }
        293 => {
            let _ = sub_a503f0(&[0_i64]);
            l.v115 = (l.v139 as i32);
            return Some(if (l.v139 != -1_i64) { 294 } else { 296 });
        }
        294 => {
            return Some(301);
        }
        295 => {
            return Some(296);
        }
        296 => {
            return Some(310);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            l.v115 = (l.v139 as i32);
            return Some(if (l.v139 != -1_i64) { 300 } else { 309 });
        }
        300 => {
            return Some(301);
        }
        301 => {
            return Some(if ((l.v115 as i64) == 2_i64) { 302 } else { 305 });
        }
        302 => {
            return Some(if (l.v140 != 0_i64) { 303 } else { 304 });
        }
        303 => {
            let _ = free(&[(0_i64.wrapping_add(0_i64))]);
            return Some(304);
        }
        304 => {
            return Some(308);
        }
        305 => {
            let _ = sub_6e6820(&[0_i64]);
            return Some(if ((l.v145 != 0_i64) && (_InterlockedDecrement64(&[l.v145]) == 0_i64)) { 306 } else { 307 });
        }
        306 => {
            let _ = sub_a50490(&[0_i64, 0_i64]);
            return Some(307);
        }
        307 => {
            return Some(308);
        }
        308 => {
            return Some(309);
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v103 = (l.v103 as i64).wrapping_add(8_i64);
            return Some(if (l.v102 != l.v103) { 252 } else { 311 });
        }
        311 => {
            return Some(312);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(if (!((l.v122 as i64) != 0_i64)) { 314 } else { 315 });
        }
        314 => {
            let _ = free(&[0_i64]);
            return Some(315);
        }
        315 => {
            l.v9 = l.v148;
            l.v7 = (l.v148.wrapping_add(8_i64));
            l.v6 = (l.v148.wrapping_add(16_i64));
            let _ = memcpy(&[0_i64, 0_i64, 0_i64]);
            return Some(if ((l.v125.wrapping_add(40_i64)) != 0_i64) { 316 } else { 317 });
        }
        316 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v125.wrapping_add(48_i64))]); 0_i64 })]);
            return Some(317);
        }
        317 => {
            return Some(106);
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

// split-helper 9/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part8(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_172770 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1774c90 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_30d440 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_34ccb0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e9500 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e9820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            let _ = sub_6e9820(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            let _ = sub_6e9500(&[0_i64]);
            l.v89 = l.v139;
            return Some(238);
        }
        321 => {
            return Some(322);
        }
        322 => {
            l.v69 = (l.ptr.wrapping_add(0_i64));
            return Some(323);
        }
        323 => {
            l.v127 = 0_i64;
            l.v128 = (0_i64.wrapping_add(1_i64));
            l.v129 = 0_i64;
            let _ = ((l.v148.wrapping_add(8_i64)), 1610612768_i64);
            l.v147 = l.v127;
            let _ = (l.v148, 0_i64);
            return Some(if ((l.v69.wrapping_add(3_i64)) != 0_i64) { 324 } else { 325 });
        }
        324 => {
            l.v139 = l.v69;
            l.v140 = 0_i64;
            let _ = ((l.v141.wrapping_add(0_i64)), (l.v69.wrapping_add(3_i64)));
            let _ = ((l.v141.wrapping_add(1_i64)), 0_i64);
            l.v142 = (l.v69.wrapping_add(4_i64));
            let _ = (0_i64, 0_i64);
            l.v78 = (sub_34ccb0(&[0_i64, 0_i64, 0_i64, 0_i64]) as i8);
            return Some(326);
        }
        325 => {
            l.v78 = (sub_1774c90(&[0_i64, 0_i64]) as i8);
            return Some(326);
        }
        326 => {
            return Some(if ((l.v78 as i64) == 0_i64) { 327 } else { 336 });
        }
        327 => {
            l.v75 = l.v127;
            l.v76 = l.v128;
            l.v77 = l.v129;
            return Some(if (l.v69 == 1_i64) { 328 } else { 331 });
        }
        328 => {
            l.v79 = ((l.v69.wrapping_add(1_i64)) & 3_i64);
            return Some(if (((l.v79.wrapping_sub(2_i64)) >= 2_i64) && (l.v79 != 0_i64)) { 329 } else { 330 });
        }
        329 => {
            let _ = ((0_i64.wrapping_add(1_i64)).wrapping_sub(1_i64));
            return Some(330);
        }
        330 => {
            return Some(334);
        }
        331 => {
            return Some(if ((l.v69 == 0_i64) && ((l.v69.wrapping_add(2_i64)) != 0_i64)) { 332 } else { 333 });
        }
        332 => {
            let _ = free(&[(0_i64.wrapping_add(1_i64))]);
            return Some(333);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = free(&[0_i64]);
            l.v68 = 2_i64;
            return Some(187);
        }
        335 => {
            return Some(336);
        }
        336 => {
            return Some(337);
        }
        337 => {
            let _ = sub_172770(&[0_i64, 0_i64, 0_i64, 0_i64, 0_i64]);
            return Some(338);
        }
        338 => {
            return Some(343);
        }
        339 => {
            return Some(if ((l.v61 as i64) < 0_i64) { 340 } else { 342 });
        }
        340 => {
            return Some(170);
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(343);
        }
        343 => {
            l.v139 = (l.v132 as i64);
            l.v140 = 0_i64;
            let _ = sub_30d440(&[0_i64, 0_i64, 0_i64]);
            l.v75 = l.src;
            l.v76 = (l.ptr.wrapping_add(0_i64));
            l.v77 = (l.ptr.wrapping_add(1_i64));
            return Some(193);
        }
        344 => {
            return Some(345);
        }
        345 => {
            return Some(346);
        }
        346 => {
            return Some(if ((l.v9.wrapping_add(72_i64)) != 0_i64) { 347 } else { 348 });
        }
        347 => {
            let _ = free(&[({ let _ = (({ let _ = (0_i64, [0_i64]); 0_i64 }), [(l.v9.wrapping_add(80_i64))]); 0_i64 })]);
            return Some(348);
        }
        348 => {
            return Some(158);
        }
        349 => {
            return Some(350);
        }
        350 => {
            let _ = (l.v124, -1_i64);
            l.result = (5_i64 as i8);
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            let _ = ((l.v9.wrapping_add(2144_i64)), (l.result as i64));
            l._ret = ((l.result as i64) as i8);
            return None;
        }
        353 => {
            return Some(354);
        }
        354 => {
            return Some(256);
        }
        355 => {
            return Some(356);
        }
        356 => {
            return Some(112);
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v14 = (l.a2.wrapping_add(2152_i64));
            return Some(if ((l.v14.wrapping_add(2152_i64)) == 0_i64) { 359 } else { 361 });
        }
        359 => {
            return Some(75);
        }
        _ => None,
    }
}

// split-helper 10/10 | addr=0x6e7650 | source=crates/kr-data/src/fetch.rs:107 | blocks=360..368
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e7650_part9(l: &mut Locals6E7650, pc: usize) -> Option<usize> {
    match pc {
        360 => {
            return Some(361);
        }
        361 => {
            return Some(85);
        }
        362 => {
            return Some(363);
        }
        363 => {
            return Some(142);
        }
        364 => {
            return Some(365);
        }
        365 => {
            return Some(153);
        }
        366 => {
            return Some(367);
        }
        367 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6e7650 | size=5802B | source=crates/kr-data/src/fetch.rs:107
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e7650(mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64, mut a5: i64, mut a6: i64) -> i8 {
    let mut l = Locals6E7650 {
        a1,
        a2,
        a3,
        a4,
        a5,
        a6,
        dest: 0_i64,
        ptr: 0_i64,
        result: 0_i8,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_i64,
        v102: 0_i64,
        v103: 0_i64,
        v104: 0_i64,
        v105: 0_i64,
        v106: 0_i64,
        v107: 0_i64,
        v108: 0_i64,
        v109: 0_i8,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_i8,
        v112: 0_i64,
        v113: 0_i64,
        v114: 0_i8,
        v115: 0_i32,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i8,
        v12: 0_i64,
        v120: 0_i64,
        v121: 0_i64,
        v122: false,
        v123: 0_i8,
        v124: 0_i64,
        v125: 0_i64,
        v126: 0_i64,
        v127: 0_i64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i128,
        v131: 0_i64,
        v132: 0_u64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_i128,
        v138: 0_i64,
        v139: 0_i64,
        v14: 0_i64,
        v140: 0_i64,
        v141: 0_i64,
        v142: 0_i64,
        v144: 0_i64,
        v145: 0_i64,
        v146: 0_i64,
        v147: 0_i64,
        v148: 0_i64,
        v149: 0_i64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v16: 0_u64,
        v18: 0_i128,
        v19: 0_i128,
        v20: 0_i64,
        v21: 0_i64,
        v22: 0_i128,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i8,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i64,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i8,
        v37: 0_i64,
        v38: 0_i64,
        v39: 0_i64,
        v40: 0_i8,
        v41: 0_i64,
        v42: 0_i64,
        v43: 0_i64,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i64,
        v49: 0_i32,
        v50: 0_i8,
        v51: 0_i8,
        v52: 0_i8,
        v53: 0_i64,
        v54: 0_i32,
        v55: 0_i32,
        v56: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_u64,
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
        v73: 0.0_f64,
        v74: 0.0_f64,
        v75: 0_i64,
        v76: 0_i64,
        v77: 0_i64,
        v78: 0_i8,
        v79: 0_i64,
        v80: 0_u64,
        v81: 0_u64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_i128,
        v86: 0_i128,
        v87: 0_i64,
        v88: 0.0_f64,
        v89: 0_i64,
        v9: 0_i64,
        v90: 0_i64,
        v91: 0_i128,
        v93: 0_i32,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_u16,
        _ret: 0_i8,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6e7650_part0(&mut l, _pc),
            1 => sub_6e7650_part1(&mut l, _pc),
            2 => sub_6e7650_part2(&mut l, _pc),
            3 => sub_6e7650_part3(&mut l, _pc),
            4 => sub_6e7650_part4(&mut l, _pc),
            5 => sub_6e7650_part5(&mut l, _pc),
            6 => sub_6e7650_part6(&mut l, _pc),
            7 => sub_6e7650_part7(&mut l, _pc),
            8 => sub_6e7650_part8(&mut l, _pc),
            9 => sub_6e7650_part9(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// split-locals | addr=0x6e8d00 | source=crates/kr-data/src/fetch.rs:? | blocks=133 | chunks=4
#[allow(dead_code)]
struct Locals6E8D00 {
    a1: i64,
    a2: i64,
    a3: i64,
    dest: i64,
    i: i64,
    ptr: i64,
    result: i64,
    v10: i128,
    v12: i64,
    v13: i128,
    v15: i32,
    v16: i64,
    v17: i64,
    v18: i64,
    v19: u16,
    v22: i8,
    v23: i64,
    v24: i64,
    v25: i64,
    v26: i64,
    v27: i64,
    v28: i64,
    v29: i64,
    v30: i64,
    v31: i64,
    v32: i8,
    v33: i8,
    v34: i64,
    v35: i64,
    v36: i64,
    v37: i8,
    v38: i32,
    v39: i64,
    v40: i64,
    v41: i8,
    v42: i64,
    v43: i64,
    v44: i8,
    v45: i64,
    v46: i64,
    v47: i64,
    v48: i8,
    v49: i64,
    v5: i64,
    v50: i64,
    v51: i64,
    v52: i64,
    v53: i64,
    v54: i64,
    v55: i64,
    v57: i64,
    v58: i64,
    v59: i64,
    v6: u64,
    v60: i64,
    v61: i64,
    v63: i64,
    v64: i64,
    v65: i64,
    v8: i64,
    v9: i128,
    _ret: i64,
}

// split-helper 1/4 | addr=0x6e8d00 | source=crates/kr-data/src/fetch.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e8d00_part0(l: &mut Locals6E8D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedCompareExchange8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_209230 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_225270 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e93b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a503f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        0 => {
            l.v58 = 0_i64;
            l.result = (l.a1.wrapping_add(2144_i64));
            return Some(match l.result {
                3_i64 => 2, /* unrecovered variant at 0x6e8d00 */
                4_i64 => 15, /* unrecovered variant at 0x6e8d00 */
                5_i64 => 19, /* unrecovered variant at 0x6e8d00 */
                _ => 25, /* unrecovered default arm at 0x6e8d00 */
            });
        }
        1 => {
            return Some(2);
        }
        2 => {
            l.v43 = (l.a1.wrapping_add(2152_i64));
            let _ = ((l.v43.wrapping_add(2152_i64)), 1_i64);
            l.v44 = ((l.v43.wrapping_add(2120_i64)) as i8);
            let _ = ((l.v43.wrapping_add(2120_i64)), 1_i64);
            return Some(if ((l.v44 as i64) == 0_i64) { 3 } else { 6 });
        }
        3 => {
            l.v45 = (l.v43.wrapping_add(2104_i64));
            l.v46 = (l.v43.wrapping_add(2112_i64));
            let _ = ((l.v43.wrapping_add(2104_i64)), 0_i64);
            l.v47 = (l.v43.wrapping_add(2120_i64));
            let _ = ((l.v43.wrapping_add(2120_i64)), 0_i64);
            return Some(if (l.v45 != 0_i64) { 4 } else { 5 });
        }
        4 => {
            let _ = ({ let _ = l.v46; ({ let _ = l.a2; ({ let _ = l.a3; l.v47 }) }) });
            return Some(5);
        }
        5 => {
            return Some(6);
        }
        6 => {
            l.v48 = ((l.v43.wrapping_add(2144_i64)) as i8);
            let _ = ((l.v43.wrapping_add(2144_i64)), 1_i64);
            return Some(if ((l.v48 as i64) == 0_i64) { 7 } else { 10 });
        }
        7 => {
            l.v49 = (l.v43.wrapping_add(2128_i64));
            l.v50 = (l.v43.wrapping_add(2136_i64));
            let _ = ((l.v43.wrapping_add(2128_i64)), 0_i64);
            l.v51 = (l.v43.wrapping_add(2144_i64));
            let _ = ((l.v43.wrapping_add(2144_i64)), 0_i64);
            return Some(if (l.v49 != 0_i64) { 8 } else { 9 });
        }
        8 => {
            let _ = ({ let _ = l.v50; ({ let _ = l.a2; ({ let _ = l.a3; l.v51 }) }) });
            return Some(9);
        }
        9 => {
            return Some(10);
        }
        10 => {
            l.result = (l.a1.wrapping_add(2152_i64));
            return Some(if (_InterlockedDecrement64(&[l.result]) == 0_i64) { 11 } else { 13 });
        }
        11 => {
            l._ret = sub_a503f0(&[(l.a1.wrapping_add(2152_i64))]);
            return None;
        }
        12 => {
            return Some(13);
        }
        13 => {
            l._ret = l.result;
            return None;
        }
        14 => {
            return Some(15);
        }
        15 => {
            return Some(if ((l.a1.wrapping_add(3800_i64)) == 3_i64) { 16 } else { 17 });
        }
        16 => {
            let _ = sub_6e93b0(&[(l.a1.wrapping_add(2184_i64))]);
            return Some(17);
        }
        17 => {
            return Some(27);
        }
        18 => {
            return Some(19);
        }
        19 => {
            return Some(if ((l.a1.wrapping_add(3800_i64)) == 3_i64) { 20 } else { 21 });
        }
        20 => {
            let _ = sub_6e93b0(&[(l.a1.wrapping_add(2184_i64))]);
            return Some(21);
        }
        21 => {
            return Some(if (((l.a1.wrapping_add(64_i64)) == 2_i64) && ((l.a1.wrapping_add(72_i64)) != 0_i64)) { 22 } else { 23 });
        }
        22 => {
            let _ = free(&[(l.a1.wrapping_add(80_i64))]);
            return Some(23);
        }
        23 => {
            return Some(27);
        }
        24 => {
            return Some(25);
        }
        25 => {
            l._ret = l.result;
            return None;
        }
        26 => {
            return Some(27);
        }
        27 => {
            return Some(if ((l.a1.wrapping_add(40_i64)) != 0_i64) { 28 } else { 29 });
        }
        28 => {
            let _ = free(&[(l.a1.wrapping_add(48_i64))]);
            return Some(29);
        }
        29 => {
            return Some(if (0_i64 != 0_i64) { 30 } else { 34 });
        }
        30 => {
            l.v61 = 0_i64;
            l.v54 = l.v61;
            let _ = sub_225270(&[0_i64, 1_i64, l.v54, 0_i64, 0_i64]);
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 31 } else { 33 });
        }
        31 => {
            return Some(39);
        }
        32 => {
            return Some(33);
        }
        33 => {
            return Some(38);
        }
        34 => {
            return Some(if (_InterlockedCompareExchange8(&[0_i64, 1_i64, 0_i64]) == 0_i64) { 35 } else { 37 });
        }
        35 => {
            return Some(39);
        }
        36 => {
            return Some(37);
        }
        37 => {
            return Some(38);
        }
        38 => {
            let _ = sub_209230(&[0_i64]);
            return Some(39);
        }
        39 => {
            l.v5 = (l.a1.wrapping_add(32_i64));
            l.v6 = (sub_5891a0(&[0_i64, 0_i64, l.v5]) as u64);
            l.v8 = 0_i64;
            l.v9 = (_mm_cvtsi32_si128(&[((l.v6 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
            l.v10 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(l.v9 as i64), (l.v9 as i64)]), 0_i64]), 68_i64]) as i128);
            l.i = 0_i64;
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/4 | addr=0x6e8d00 | source=crates/kr-data/src/fetch.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e8d00_part1(l: &mut Locals6E8D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _BitScanReverse = |_a: &[i64]| -> i64 { if let Some(&x) = _a.first() { if (x as u32) == 0 { 0_i64 } else { (u32::BITS - 1 - (x as u32).leading_zeros()) as i64 } } else { 0_i64 } };
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_172620 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e93b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            return Some(if true { 41 } else { 50 });
        }
        41 => {
            l.v12 = (0_i64 & (l.v6 as i64));
            l.v13 = (_mm_loadu_si128(&[(0_i64.wrapping_add(l.v12))]) as i128);
            let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v13 as i64), (l.v10 as i64)])]));
            return Some(if (0_i64 != 0_i64) { 43 } else { 45 });
        }
        42 => {
            l.i = (l.i as i64).wrapping_add(16_i64);
            return Some(40);
        }
        43 => {
            return Some(50);
        }
        44 => {
            return Some(45);
        }
        45 => {
            return Some(46);
        }
        46 => {
            return Some(if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(l.v13 as i64), -1_i64])]) != 0_i64) { 47 } else { 49 });
        }
        47 => {
            return Some(63);
        }
        48 => {
            return Some(49);
        }
        49 => {
            l.v6 = ((l.i.wrapping_add((l.v12.wrapping_add(16_i64)))) as u64);
            return Some(40);
        }
        50 => {
            return Some(51);
        }
        51 => {
            return Some(if true { 52 } else { 59 });
        }
        52 => {
            let _ = ({ let _ = 0_i64; 0_i64 });
            let _ = (0_i64, (0_i64 & (l.v12.wrapping_add(0_i64))));
            return Some(if (l.v5 == (0_i64.wrapping_sub(((261_i64.wrapping_mul(0_i64)).wrapping_sub(261_i64))))) { 53 } else { 55 });
        }
        53 => {
            return Some(59);
        }
        54 => {
            return Some(55);
        }
        55 => {
            l.v15 = ((0_i64.wrapping_sub(1_i64)) as i32);
            l.v15 = ((((((l.v15 as i64) >> 16) << 16) | (((0_i64 & (0_i64.wrapping_sub(1_i64))) as u16) as i64))) as i32);
            let _ = (0_i64, (l.v15 as i64));
            return Some(if ((l.v15 as i64) == 0_i64) { 56 } else { 58 });
        }
        56 => {
            return Some(46);
        }
        57 => {
            return Some(58);
        }
        58 => {
            return Some(51);
        }
        59 => {
            l.v16 = (0_i64.wrapping_sub((2088_i64.wrapping_mul(0_i64))));
            l.v17 = (8622616003802932173_i64.wrapping_mul(((2088_i64.wrapping_mul(0_i64)).wrapping_shr((3_i64 as u32)))));
            l.v18 = (0_i64 & (l.v17.wrapping_sub(16_i64)));
            let _ = _BitScanReverse(&[(l.v19 as i64), _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(0_i64.wrapping_add(l.v18))]), -1_i64])])]);
            let _ = (0_i64, (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[_mm_loadu_si128(&[(0_i64.wrapping_add(l.v17))]), -1_i64])]) | 65536_i64));
            let _ = ({ let _ = 0_i64; 0_i64 });
            l.v22 = (128_i64 as i8);
            return Some(if ((((l.v19 as i64) ^ 15_i64).wrapping_add(0_i64)) <= 15_i64) { 60 } else { 61 });
        }
        60 => {
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v22 = (-1_i64 as i8);
            return Some(61);
        }
        61 => {
            let _ = ((0_i64.wrapping_add(l.v17)), (l.v22 as i64));
            let _ = ((l.v8.wrapping_add((l.v18.wrapping_add(16_i64)))), (l.v22 as i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_neg()).wrapping_neg());
            l.v23 = (l.v16.wrapping_sub(260_i64));
            return Some(if (l.v23 == -1_i64) { 62 } else { 64 });
        }
        62 => {
            return Some(63);
        }
        63 => {
            l.v61 = -1_i64;
            return Some(117);
        }
        64 => {
            let _ = memcpy(&[l.dest, (l.v16.wrapping_sub(2072_i64)), 2072_i64]);
            l.v61 = l.v23;
            return Some(if (l.v23 == 2_i64) { 65 } else { 116 });
        }
        65 => {
            l.v24 = (l.dest.wrapping_add(0_i64));
            l.v25 = (l.dest.wrapping_add(1_i64));
            return Some(if (l.v63 != 0_i64) { 66 } else { 113 });
        }
        66 => {
            l.v26 = (8_i64.wrapping_mul(l.v63));
            l.v27 = 0_i64;
            l.v53 = (l.dest.wrapping_add(0_i64));
            return Some(67);
        }
        67 => {
            l.v28 = (l.v25.wrapping_add(l.v27));
            l.v29 = malloc(&[18_i64]);
            return Some(if (l.v29 == 0_i64) { 68 } else { 70 });
        }
        68 => {
            let _ = sub_16c973(&[1_i64, 18_i64]);
            l._ret = sub_6e93b0(&[l.v52]);
            return None;
        }
        69 => {
            return Some(70);
        }
        70 => {
            let _ = (l.v29, _mm_loadu_si128(&[0_i64]));
            let _ = (((l.v29.wrapping_add(1_i64)).wrapping_add(0_i64)), 25701_i64);
            return Some(if (((l.v28.wrapping_add(2152_i64)) != 0_i64) || ({ let _ = ({ l.v32 = ((l.v28.wrapping_add(2096_i64)) as i8); (l.v32 as i64) }); ({ let _ = ({ let _ = (l.v28.wrapping_add(2096_i64)); 1_i64 }); ((l.v32 as i64) != 0_i64) }) })) { 71 } else { 72 });
        }
        71 => {
            l.v54 = 2_i64;
            l.v55 = 18_i64;
            l.ptr = l.v29;
            l.v57 = 18_i64;
            return Some(81);
        }
        72 => {
            return Some(if ((l.v28.wrapping_add(16_i64)) != -1_i64) { 73 } else { 74 });
        }
        73 => {
            let _ = sub_172620(&[0_i64, 32_i64, 0_i64]);
            return Some(74);
        }
        74 => {
            let _ = ((l.v28.wrapping_add(16_i64)), 2_i64);
            let _ = ((l.v28.wrapping_add(24_i64)), 18_i64);
            let _ = ((l.v28.wrapping_add(32_i64)), l.v29);
            let _ = ((l.v28.wrapping_add(40_i64)), 18_i64);
            let _ = ((l.v28.wrapping_add(2096_i64)), 0_i64);
            return Some(if (((l.v28.wrapping_add(2152_i64)) != 0_i64) && ({ let _ = ({ l.v41 = ((l.v28.wrapping_add(2096_i64)) as i8); (l.v41 as i64) }); ({ let _ = ({ let _ = (l.v28.wrapping_add(2096_i64)); 1_i64 }); ((l.v41 as i64) == 0_i64) }) })) { 75 } else { 79 });
        }
        75 => {
            l.v42 = (l.v28.wrapping_add(16_i64));
            let _ = ((l.v28.wrapping_add(16_i64)), -1_i64);
            return Some(if (l.v42 == -1_i64) { 76 } else { 77 });
        }
        76 => {
            let _ = ((l.v28.wrapping_add(2096_i64)), 0_i64);
            l.v24 = l.v53;
            l.v54 = -1_i64;
            return Some(78);
        }
        77 => {
            let _ = memcpy(&[l.v55, (l.v28.wrapping_add(24_i64)), 2072_i64]);
            l.v54 = l.v42;
            let _ = ((l.v28.wrapping_add(2096_i64)), 0_i64);
            l.v24 = l.v53;
            return Some(78);
        }
        78 => {
            return Some(80);
        }
        79 => {
            l.v54 = -1_i64;
            return Some(80);
        }
        _ => None,
    }
}

// split-helper 3/4 | addr=0x6e8d00 | source=crates/kr-data/src/fetch.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e8d00_part2(l: &mut Locals6E8D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _InterlockedExchangeAdd8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_208fc0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2ac30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a503f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            let _ = ((l.v28.wrapping_add(2152_i64)), 1_i64);
            l.v33 = ((l.v28.wrapping_add(2120_i64)) as i8);
            let _ = ((l.v28.wrapping_add(2120_i64)), 1_i64);
            return Some(if ((l.v33 as i64) == 0_i64) { 82 } else { 85 });
        }
        82 => {
            l.v34 = (l.v28.wrapping_add(2104_i64));
            l.v35 = (l.v28.wrapping_add(2112_i64));
            let _ = ((l.v28.wrapping_add(2104_i64)), 0_i64);
            l.v36 = (l.v28.wrapping_add(2120_i64));
            let _ = ((l.v28.wrapping_add(2120_i64)), 0_i64);
            return Some(if (l.v34 != 0_i64) { 83 } else { 84 });
        }
        83 => {
            let _ = ({ let _ = l.v35; ({ let _ = l.v31; ({ let _ = l.v30; l.v36 }) }) });
            return Some(84);
        }
        84 => {
            return Some(85);
        }
        85 => {
            l.v37 = ((l.v28.wrapping_add(2144_i64)) as i8);
            let _ = ((l.v28.wrapping_add(2144_i64)), 1_i64);
            return Some(if ((l.v37 as i64) != 0_i64) { 86 } else { 90 });
        }
        86 => {
            return Some(if (_InterlockedDecrement64(&[l.v28]) != 0_i64) { 87 } else { 89 });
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
            l.v39 = (l.v28.wrapping_add(2128_i64));
            l.v40 = (l.v28.wrapping_add(2136_i64));
            let _ = ((l.v28.wrapping_add(2128_i64)), 0_i64);
            return Some(if (l.v39 != 0_i64) { 91 } else { 92 });
        }
        91 => {
            let _ = l.v40;
            return Some(92);
        }
        92 => {
            let _ = ((l.v28.wrapping_add(2144_i64)), 0_i64);
            return Some(if (_InterlockedDecrement64(&[l.v28]) != 0_i64) { 93 } else { 99 });
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v38 = (l.v54 as i32);
            return Some(if (l.v54 != -1_i64) { 95 } else { 97 });
        }
        95 => {
            return Some(102);
        }
        96 => {
            return Some(97);
        }
        97 => {
            return Some(111);
        }
        98 => {
            return Some(99);
        }
        99 => {
            return Some(100);
        }
        100 => {
            let _ = sub_a503f0(&[l.v28]);
            l.v38 = (l.v54 as i32);
            return Some(if (l.v54 != -1_i64) { 101 } else { 110 });
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(if ((l.v38 as i64) == 2_i64) { 103 } else { 106 });
        }
        103 => {
            return Some(if (l.v55 != 0_i64) { 104 } else { 105 });
        }
        104 => {
            let _ = free(&[l.ptr]);
            return Some(105);
        }
        105 => {
            return Some(109);
        }
        106 => {
            let _ = sub_a2ac30(&[l.v54]);
            return Some(if ((l.v59 != 0_i64) && (_InterlockedDecrement64(&[l.v59]) == 0_i64)) { 107 } else { 108 });
        }
        107 => {
            let _ = sub_a50490(&[l.v59, l.v60]);
            return Some(108);
        }
        108 => {
            return Some(109);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(111);
        }
        111 => {
            l.v27 = (l.v27 as i64).wrapping_add(8_i64);
            return Some(if (l.v26 != l.v27) { 67 } else { 112 });
        }
        112 => {
            return Some(113);
        }
        113 => {
            return Some(if (l.v24 != 0_i64) { 114 } else { 115 });
        }
        114 => {
            let _ = free(&[l.v25]);
            return Some(115);
        }
        115 => {
            return Some(116);
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(if ((_InterlockedExchangeAdd8(&[0_i64, 255_i64]) & 2_i64) != 0_i64) { 118 } else { 122 });
        }
        118 => {
            let _ = sub_208fc0(&[0_i64]);
            l.result = l.v61;
            return Some(if (l.v61 == -1_i64) { 119 } else { 121 });
        }
        119 => {
            l._ret = l.result;
            return None;
        }
        _ => None,
    }
}

// split-helper 4/4 | addr=0x6e8d00 | source=crates/kr-data/src/fetch.rs:? | blocks=120..133
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e8d00_part3(l: &mut Locals6E8D00, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a2ac30 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            return Some(121);
        }
        121 => {
            return Some(126);
        }
        122 => {
            l.result = l.v61;
            return Some(if (l.v61 == -1_i64) { 123 } else { 125 });
        }
        123 => {
            l._ret = l.result;
            return None;
        }
        124 => {
            return Some(125);
        }
        125 => {
            return Some(126);
        }
        126 => {
            return Some(if (l.result != 2_i64) { 127 } else { 131 });
        }
        127 => {
            let _ = sub_a2ac30(&[l.v61]);
            l.result = l.v64;
            return Some(if ((l.v64 != 0_i64) && (_InterlockedDecrement64(&[l.v64]) == 0_i64)) { 128 } else { 130 });
        }
        128 => {
            l._ret = sub_a50490(&[l.v64, l.v65]);
            return None;
        }
        129 => {
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            l._ret = l.result;
            return None;
        }
        132 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6e8d00 | size=1701B | source=crates/kr-data/src/fetch.rs:?
// attributed_module=futures_channel::oneshot | attr_crate=futures-channel | attr_source=/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/futures-channel-0.3.34/src/oneshot.rs:130 | confidence=high
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e8d00(mut a1: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut l = Locals6E8D00 {
        a1,
        a2,
        a3,
        dest: 0_i64,
        i: 0_i64,
        ptr: 0_i64,
        result: 0_i64,
        v10: 0_i128,
        v12: 0_i64,
        v13: 0_i128,
        v15: 0_i32,
        v16: 0_i64,
        v17: 0_i64,
        v18: 0_i64,
        v19: 0_u16,
        v22: 0_i8,
        v23: 0_i64,
        v24: 0_i64,
        v25: 0_i64,
        v26: 0_i64,
        v27: 0_i64,
        v28: 0_i64,
        v29: 0_i64,
        v30: 0_i64,
        v31: 0_i64,
        v32: 0_i8,
        v33: 0_i8,
        v34: 0_i64,
        v35: 0_i64,
        v36: 0_i64,
        v37: 0_i8,
        v38: 0_i32,
        v39: 0_i64,
        v40: 0_i64,
        v41: 0_i8,
        v42: 0_i64,
        v43: 0_i64,
        v44: 0_i8,
        v45: 0_i64,
        v46: 0_i64,
        v47: 0_i64,
        v48: 0_i8,
        v49: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v51: 0_i64,
        v52: 0_i64,
        v53: 0_i64,
        v54: 0_i64,
        v55: 0_i64,
        v57: 0_i64,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_u64,
        v60: 0_i64,
        v61: 0_i64,
        v63: 0_i64,
        v64: 0_i64,
        v65: 0_i64,
        v8: 0_i64,
        v9: 0_i128,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6e8d00_part0(&mut l, _pc),
            1 => sub_6e8d00_part1(&mut l, _pc),
            2 => sub_6e8d00_part2(&mut l, _pc),
            3 => sub_6e8d00_part3(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}

// evidence=ida-playable | addr=0x6e93b0 | size=325B | source=crates/kr-data/src/fetch.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e93b0(mut a1: i64) {
    let mut v2: i32 = 0_i32;
    let mut v3: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d16b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_3d1d60 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5e8e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v2 = ((a1.wrapping_add(184_i64)) as i32);
                _pc = if ((a1.wrapping_add(184_i64)) != 0_i64) { 1 } else { 29 };
            }
            1 => {
                _pc = if ((v2 as i64) == 3_i64) { 2 } else { 3 };
            }
            2 => {
                let _ = sub_5e8e10(&[(a1.wrapping_add(192_i64))]);
                _pc = 21;
            }
            3 => {
                _pc = if ((v2 as i64) != 4_i64) { 4 } else { 6 };
            }
            4 => {
                return;
            }
            5 => {
                _pc = 6;
            }
            6 => {
                let _ = sub_3d1d60(&[(a1.wrapping_add(248_i64))]);
                v3 = (a1.wrapping_add(248_i64));
                _pc = if ((v3 != 0_i64) && (_InterlockedDecrement64(&[v3]) == 0_i64)) { 7 } else { 8 };
            }
            7 => {
                let _ = sub_3d16b0(&[(a1.wrapping_add(248_i64))]);
                _pc = 8;
            }
            8 => {
                _pc = if ((a1.wrapping_add(192_i64)) != 0_i64) { 9 } else { 10 };
            }
            9 => {
                let _ = free(&[(a1.wrapping_add(200_i64))]);
                _pc = 10;
            }
            10 => {
                v4 = (a1.wrapping_add(224_i64));
                v5 = (a1.wrapping_add(232_i64));
                _pc = if (v5 != 0_i64) { 11 } else { 18 };
            }
            11 => {
                v6 = (v4.wrapping_add(4_i64));
                _pc = 12;
            }
            12 => {
                _pc = if ((v6.wrapping_sub(4_i64)) != 0_i64) { 13 } else { 14 };
            }
            13 => {
                let _ = free(&[(v6.wrapping_sub(3_i64))]);
                _pc = 14;
            }
            14 => {
                _pc = if ((v6.wrapping_sub(1_i64)) != 0_i64) { 15 } else { 16 };
            }
            15 => {
                _pc = 16;
            }
            16 => {
                v6 = (v6 as i64).wrapping_add(6_i64);
                v5 = (v5 as i64).wrapping_sub(1_i64) as i64;
                _pc = if (v5 != 0_i64) { 12 } else { 17 };
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = if ((a1.wrapping_add(216_i64)) != 0_i64) { 19 } else { 20 };
            }
            19 => {
                let _ = free(&[v4]);
                _pc = 20;
            }
            20 => {
                _pc = 21;
            }
            21 => {
                _pc = if ((a1.wrapping_add(144_i64)) > 0_i64) { 22 } else { 23 };
            }
            22 => {
                let _ = free(&[(a1.wrapping_add(152_i64))]);
                _pc = 23;
            }
            23 => {
                _pc = if ((a1.wrapping_add(88_i64)) >= 11_i64) { 24 } else { 28 };
            }
            24 => {
                v7 = 96_i64;
                _pc = if ((a1.wrapping_add(104_i64)) != 0_i64) { 25 } else { 27 };
            }
            25 => {
                _pc = 33;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = 35;
            }
            29 => {
                _pc = if (((a1.wrapping_add(24_i64)) >= 11_i64) && ((a1.wrapping_add(40_i64)) != 0_i64)) { 30 } else { 31 };
            }
            30 => {
                let _ = free(&[(a1.wrapping_add(32_i64))]);
                _pc = 31;
            }
            31 => {
                v7 = 8_i64;
                _pc = if (a1 > 0_i64) { 32 } else { 34 };
            }
            32 => {
                _pc = 33;
            }
            33 => {
                let _ = free(&[(a1.wrapping_add(v7))]);
                _pc = 34;
            }
            34 => {
                _pc = 35;
            }
            35 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// evidence=ida-playable | addr=0x6e9500 | size=468B | source=crates/kr-data/src/fetch.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e9500(mut dest: i64, mut a2: i64, mut a3: i64) -> i64 {
    let mut i: i64 = 0_i64;
    let mut result: i64 = 0_i64;
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: u64 = 0_u64;
    let mut v13: i128 = 0_i128;
    let mut v14: i128 = 0_i128;
    let mut v15: i64 = 0_i64;
    let mut v17: i64 = 0_i64;
    let mut v18: i128 = 0_i128;
    let mut v20: i64 = 0_i64;
    let mut v21: i64 = 0_i64;
    let mut v23: i8 = 0_i8;
    let mut v24: u64 = 0_u64;
    let mut v6: u64 = 0_u64;
    let mut v7: i64 = 0_i64;
    #[allow(non_snake_case)] let _mm_cmpeq_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_cvtsi32_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_load_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_loadu_si128 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_movemask_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_epi32 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shuffle_pd = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_shufflelo_epi16 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_sub_epi64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let _mm_unpacklo_epi8 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_19f850 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5891a0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                v6 = (sub_5891a0(&[0_i64, 0_i64, a2]) as u64);
                _pc = if (0_i64 == 0_i64) { 1 } else { 2 };
            }
            1 => {
                v24 = ((v6 as i64) as u64);
                let _ = sub_19f850(&[v7]);
                v6 = ((v24 as i64) as u64);
                _pc = 2;
            }
            2 => {
                v10 = 0_i64;
                v11 = 0_i64;
                v12 = (((v6 as i64).wrapping_shr((57_i64 as u32))) as u64);
                v13 = (_mm_cvtsi32_si128(&[((v6 as i64).wrapping_shr((57_i64 as u32)))]) as i128);
                v14 = (_mm_shuffle_epi32(&[_mm_shufflelo_epi16(&[_mm_unpacklo_epi8(&[(v13 as i64), (v13 as i64)]), 0_i64]), 68_i64]) as i128);
                v15 = 0_i64;
                i = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 21 };
            }
            4 => {
                v17 = (0_i64 & (v6 as i64));
                v18 = (_mm_loadu_si128(&[(0_i64.wrapping_add(v17))]) as i128);
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v18 as i64), (v14 as i64)])]));
                _pc = if (0_i64 != 0_i64) { 6 } else { 8 };
            }
            5 => {
                i = (i as i64).wrapping_add(16_i64);
                _pc = 3;
            }
            6 => {
                _pc = 21;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                _pc = 9;
            }
            9 => {
                _pc = if (v15 != 1_i64) { 10 } else { 14 };
            }
            10 => {
                let _ = (0_i64, _mm_movemask_epi8(&[(v18 as i64)]));
                _pc = if (0_i64 == 0_i64) { 11 } else { 13 };
            }
            11 => {
                v15 = 0_i64;
                _pc = 20;
            }
            12 => {
                _pc = 13;
            }
            13 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                let _ = (0_i64, (0_i64 & (v17.wrapping_add(0_i64))));
                _pc = 14;
            }
            14 => {
                _pc = if (_mm_movemask_epi8(&[_mm_cmpeq_epi8(&[(v18 as i64), -1_i64])]) != 0_i64) { 15 } else { 19 };
            }
            15 => {
                v23 = ((0_i64.wrapping_add(0_i64)) as i8);
                _pc = if ((v23 as i64) >= 0_i64) { 16 } else { 17 };
            }
            16 => {
                let _ = (0_i64, _mm_movemask_epi8(&[_mm_load_si128(&[0_i64])]));
                let _ = ({ let _ = 0_i64; 0_i64 });
                v23 = ((0_i64.wrapping_add(0_i64)) as i8);
                _pc = 17;
            }
            17 => {
                let _ = ((0_i64.wrapping_add(0_i64)), (v12 as i64));
                let _ = ((v10.wrapping_add(((v11 & (0_i64.wrapping_sub(16_i64))).wrapping_add(16_i64)))), (v12 as i64));
                let _ = (0_i64, _mm_sub_epi64(&[_mm_loadu_si128(&[0_i64]), _mm_shuffle_pd(&[_mm_cvtsi32_si128(&[((v23 as i64) & 1_i64)]), 0_i64, 2_i64])]));
                let _ = ((v10.wrapping_add(((-2088_i64.wrapping_mul(0_i64)).wrapping_sub(2088_i64)))), a2);
                result = memcpy(&[(v10.wrapping_add(((-2088_i64.wrapping_mul(0_i64)).wrapping_sub(2080_i64)))), a3, 2080_i64]);
                let _ = (dest, -1_i64);
                return result;
            }
            18 => {
                _pc = 19;
            }
            19 => {
                v15 = 1_i64;
                _pc = 20;
            }
            20 => {
                v6 = ((i.wrapping_add((v17.wrapping_add(16_i64)))) as u64);
                _pc = 3;
            }
            21 => {
                _pc = 22;
            }
            22 => {
                _pc = if true { 23 } else { 30 };
            }
            23 => {
                let _ = ({ let _ = 0_i64; 0_i64 });
                v20 = (-2088_i64.wrapping_mul((0_i64 & (v17.wrapping_add(0_i64)))));
                _pc = if (a2 == (0_i64.wrapping_add((v20.wrapping_sub(2088_i64))))) { 24 } else { 26 };
            }
            24 => {
                _pc = 30;
            }
            25 => {
                _pc = 26;
            }
            26 => {
                let _ = (0_i64, (0_i64.wrapping_sub(1_i64)));
                let _ = (((0_i64 as u16) as i64), (0_i64 & (0_i64.wrapping_sub(1_i64))));
                let _ = (0_i64, 0_i64);
                _pc = if (0_i64 == 0_i64) { 27 } else { 29 };
            }
            27 => {
                _pc = 9;
            }
            28 => {
                _pc = 29;
            }
            29 => {
                _pc = 22;
            }
            30 => {
                v21 = (0_i64.wrapping_add((v20.wrapping_sub(2080_i64))));
                let _ = memcpy(&[dest, v21, 2080_i64]);
                return memcpy(&[v21, a3, 2080_i64]);
            }
            31 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
    0_i64
}

// evidence=ida-playable | addr=0x6e96e0 | size=319B | source=crates/kr-data/src/fetch.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e96e0(mut a1: i64, mut a2: i64, mut a3: i64) {
    let mut v10: i64 = 0_i64;
    let mut v11: i64 = 0_i64;
    let mut v12: i8 = 0_i8;
    let mut v13: i64 = 0_i64;
    let mut v14: i64 = 0_i64;
    let mut v15: i64 = 0_i64;
    let mut v4: i64 = 0_i64;
    let mut v5: i64 = 0_i64;
    let mut v6: i64 = 0_i64;
    let mut v7: i64 = 0_i64;
    let mut v8: i8 = 0_i8;
    let mut v9: i64 = 0_i64;
    #[allow(non_snake_case)] let _InterlockedDecrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6e6820 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a503f0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_a50490 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        match _pc {
            0 => {
                _pc = if (a1 == 2_i64) { 1 } else { 31 };
            }
            1 => {
                v4 = (a1.wrapping_add(16_i64));
                v5 = (a1.wrapping_add(24_i64));
                _pc = if (v5 != 0_i64) { 2 } else { 27 };
            }
            2 => {
                v6 = 0_i64;
                _pc = 3;
            }
            3 => {
                _pc = if true { 4 } else { 19 };
            }
            4 => {
                v7 = (v4.wrapping_add(v6));
                let _ = ((v7.wrapping_add(2152_i64)), 1_i64);
                v8 = ((v7.wrapping_add(2120_i64)) as i8);
                let _ = ((v7.wrapping_add(2120_i64)), 1_i64);
                _pc = if ((v8 as i64) == 0_i64) { 5 } else { 8 };
            }
            5 => {
                v9 = (v7.wrapping_add(2104_i64));
                v10 = (v7.wrapping_add(2112_i64));
                let _ = ((v7.wrapping_add(2104_i64)), 0_i64);
                v11 = (v7.wrapping_add(2120_i64));
                let _ = ((v7.wrapping_add(2120_i64)), 0_i64);
                _pc = if (v9 != 0_i64) { 6 } else { 7 };
            }
            6 => {
                let _ = ({ let _ = v10; ({ let _ = a2; ({ let _ = a3; v11 }) }) });
                _pc = 7;
            }
            7 => {
                _pc = 8;
            }
            8 => {
                v12 = ((v7.wrapping_add(2144_i64)) as i8);
                let _ = ((v7.wrapping_add(2144_i64)), 1_i64);
                _pc = if ((v12 as i64) == 0_i64) { 9 } else { 11 };
            }
            9 => {
                _pc = 19;
            }
            10 => {
                _pc = 11;
            }
            11 => {
                _pc = if (_InterlockedDecrement64(&[(v4.wrapping_add(v6))]) == 0_i64) { 12 } else { 14 };
            }
            12 => {
                _pc = 25;
            }
            13 => {
                _pc = 14;
            }
            14 => {
                _pc = 15;
            }
            15 => {
                _pc = if (v5 == 0_i64) { 16 } else { 18 };
            }
            16 => {
                _pc = 28;
            }
            17 => {
                _pc = 18;
            }
            18 => {
                _pc = 3;
            }
            19 => {
                v13 = (v7.wrapping_add(2128_i64));
                v14 = (v7.wrapping_add(2136_i64));
                let _ = ((v7.wrapping_add(2128_i64)), 0_i64);
                _pc = if (v13 != 0_i64) { 20 } else { 21 };
            }
            20 => {
                let _ = v14;
                _pc = 21;
            }
            21 => {
                let _ = ((v7.wrapping_add(2144_i64)), 0_i64);
                _pc = if (_InterlockedDecrement64(&[(v4.wrapping_add(v6))]) != 0_i64) { 22 } else { 24 };
            }
            22 => {
                _pc = 15;
            }
            23 => {
                _pc = 24;
            }
            24 => {
                _pc = 25;
            }
            25 => {
                let _ = sub_a503f0(&[(v4.wrapping_add(v6))]);
                _pc = 15;
            }
            26 => {
                _pc = 27;
            }
            27 => {
                _pc = 28;
            }
            28 => {
                _pc = if ((a1.wrapping_add(8_i64)) != 0_i64) { 29 } else { 30 };
            }
            29 => {
                let _ = free(&[v4]);
                _pc = 30;
            }
            30 => {
                _pc = 34;
            }
            31 => {
                let _ = sub_6e6820(&[a1]);
                v15 = (a1.wrapping_add(2064_i64));
                _pc = if ((v15 != 0_i64) && (_InterlockedDecrement64(&[v15]) == 0_i64)) { 32 } else { 33 };
            }
            32 => {
                let _ = sub_a50490(&[(a1.wrapping_add(2064_i64)), (a1.wrapping_add(2072_i64))]);
                _pc = 33;
            }
            33 => {
                _pc = 34;
            }
            34 => {
                break 'cfg;
            }
            _ => break 'cfg,
        }
    }
}

// split-locals | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1315 | chunks=33
#[allow(dead_code)]
struct Locals6E9820 {
    a1: u64,
    a2: u64,
    result: i64,
    src: i64,
    v10: i64,
    v100: i64,
    v101: u64,
    v102: u64,
    v103: u64,
    v104: u64,
    v105: u64,
    v106: u64,
    v107: u64,
    v108: u64,
    v109: u64,
    v11: i64,
    v110: i64,
    v111: u64,
    v112: i64,
    v113: u64,
    v114: i64,
    v115: i64,
    v116: i64,
    v117: i64,
    v118: i64,
    v119: i64,
    v12: i8,
    v120: i64,
    v121: i128,
    v122: i64,
    v123: i64,
    v124: i64,
    v125: u64,
    v126: u64,
    v127: u64,
    v128: i64,
    v129: i64,
    v13: i64,
    v130: i64,
    v131: i64,
    v132: i64,
    v133: i64,
    v134: i64,
    v135: u64,
    v136: u64,
    v137: u64,
    v138: u64,
    v139: u64,
    v14: i64,
    v140: u64,
    v141: u64,
    v142: u64,
    v143: u64,
    v144: u64,
    v145: u64,
    v146: i64,
    v147: u64,
    v148: i64,
    v149: u64,
    v15: i64,
    v150: i64,
    v151: i64,
    v152: i64,
    v153: i64,
    v154: i64,
    v155: i64,
    v156: i64,
    v157: i64,
    v158: i64,
    v159: i128,
    v16: i64,
    v160: i64,
    v161: i64,
    v162: i64,
    v163: i64,
    v164: u64,
    v165: u64,
    v166: u64,
    v167: i64,
    v168: i64,
    v169: i64,
    v17: i64,
    v170: i64,
    v171: u64,
    v172: i64,
    v173: i64,
    v174: i64,
    v175: u64,
    v176: i64,
    v177: i64,
    v178: i64,
    v179: i64,
    v18: i64,
    v180: i64,
    v181: i64,
    v182: i64,
    v183: u64,
    v184: i64,
    v185: i64,
    v186: u64,
    v187: i64,
    v188: i8,
    v189: i64,
    v19: i8,
    v190: i64,
    v191: i8,
    v192: i64,
    v193: i64,
    v194: i64,
    v195: i64,
    v196: i64,
    v197: i64,
    v198: i8,
    v199: i64,
    v2: u64,
    v20: i8,
    v200: i64,
    v201: i64,
    v202: i64,
    v203: i64,
    v204: u64,
    v205: i64,
    v206: u64,
    v207: i64,
    v208: u64,
    v209: i64,
    v21: u64,
    v210: i64,
    v211: i64,
    v212: i64,
    v213: i64,
    v214: i64,
    v215: u64,
    v216: u64,
    v217: i64,
    v218: i64,
    v219: i64,
    v22: i64,
    v220: i64,
    v221: i64,
    v222: i64,
    v223: i64,
    v224: i64,
    v225: i64,
    v226: u64,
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
    v239: i64,
    v24: i64,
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
    v25: i8,
    v250: i64,
    v251: i64,
    v252: i64,
    v253: i64,
    v254: i64,
    v255: i64,
    v256: i64,
    v257: i64,
    v258: i64,
    v259: i64,
    v26: i64,
    v260: i64,
    v261: i64,
    v262: i64,
    v263: i64,
    v264: i64,
    v265: i64,
    v266: i64,
    v267: i64,
    v268: i64,
    v269: i64,
    v27: i64,
    v270: i64,
    v271: i64,
    v272: i64,
    v273: i64,
    v274: i64,
    v275: i64,
    v276: i64,
    v277: i64,
    v278: i64,
    v279: i64,
    v28: i8,
    v280: i64,
    v281: i64,
    v282: i64,
    v283: i64,
    v284: i64,
    v285: i64,
    v286: i64,
    v287: i64,
    v289: i64,
    v29: i64,
    v290: i64,
    v291: i64,
    v292: i64,
    v293: i64,
    v294: i64,
    v295: i128,
    v296: u64,
    v297: i64,
    v298: u64,
    v299: i64,
    v30: i64,
    v300: i64,
    v301: u64,
    v302: i64,
    v303: i64,
    v304: u64,
    v305: u64,
    v306: u64,
    v307: i64,
    v308: u64,
    v309: i64,
    v31: i64,
    v310: i64,
    v311: i64,
    v312: u64,
    v313: i64,
    v314: u64,
    v315: i64,
    v316: f64,
    v317: i64,
    v318: u64,
    v319: u64,
    v32: i64,
    v320: i64,
    v321: u64,
    v322: i64,
    v323: i64,
    v324: i64,
    v325: i8,
    v326: i64,
    v327: i64,
    v328: i64,
    v329: i64,
    v33: i64,
    v330: u64,
    v331: u64,
    v332: i64,
    v333: u64,
    v334: i128,
    v335: i64,
    v336: u64,
    v337: i8,
    v338: i8,
    v339: i8,
    v34: i64,
    v340: i8,
    v341: i8,
    v342: i64,
    v343: i64,
    v344: i64,
    v345: i64,
    v346: i64,
    v347: i64,
    v348: i64,
    v35: i64,
    v350: i64,
    v351: i64,
    v352: i64,
    v353: i64,
    v354: i64,
    v355: i64,
    v356: i64,
    v358: i128,
    v36: i64,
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
    v385: u64,
    v387: i64,
    v388: i64,
    v389: i64,
    v39: i64,
    v390: u64,
    v391: i64,
    v392: i64,
    v393: i64,
    v394: i64,
    v395: i64,
    v396: i64,
    v397: i64,
    v398: i64,
    v399: i64,
    v4: u64,
    v40: i64,
    v400: i64,
    v401: i64,
    v402: i64,
    v403: u64,
    v404: i64,
    v405: u64,
    v406: i64,
    v408: i128,
    v41: i64,
    v410: i64,
    v411: i64,
    v412: i64,
    v413: i64,
    v414: i64,
    v415: i64,
    v416: i64,
    v417: i64,
    v418: i64,
    v419: u64,
    v42: i64,
    v420: i64,
    v421: i64,
    v422: u64,
    v423: i64,
    v424: u64,
    v425: i64,
    v43: i64,
    v430: i128,
    v431: i64,
    v432: i64,
    v433: i64,
    v434: i64,
    v435: i64,
    v436: i64,
    v437: i64,
    v438: i64,
    v439: i64,
    v44: i64,
    v440: i64,
    v441: i64,
    v442: i64,
    v443: i64,
    v444: u64,
    v445: i64,
    v446: i64,
    v447: i64,
    v448: i64,
    v449: i64,
    v45: i64,
    v450: i64,
    v456: i128,
    v459: i64,
    v46: i64,
    v460: i64,
    v461: i64,
    v462: i64,
    v463: i64,
    v464: i64,
    v465: i64,
    v466: i64,
    v467: i64,
    v468: i64,
    v469: i64,
    v47: i64,
    v470: i64,
    v471: i64,
    v472: i64,
    v473: i64,
    v474: i64,
    v475: i64,
    v476: i64,
    v477: i64,
    v478: i64,
    v479: i64,
    v48: i64,
    v480: i64,
    v481: i64,
    v482: i64,
    v483: i64,
    v484: i64,
    v485: i64,
    v486: i64,
    v487: i64,
    v488: i64,
    v489: i64,
    v49: i64,
    v490: i64,
    v491: i64,
    v492: i64,
    v493: i64,
    v494: i64,
    v495: i64,
    v496: i64,
    v497: i64,
    v498: i64,
    v499: i64,
    v5: i64,
    v50: i64,
    v500: i64,
    v501: i64,
    v502: i64,
    v503: u64,
    v504: u64,
    v505: i64,
    v506: i64,
    v507: i64,
    v508: i64,
    v509: i64,
    v51: u64,
    v510: i64,
    v511: i64,
    v512: i64,
    v513: i64,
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
    v526: u64,
    v527: i64,
    v528: i64,
    v529: u64,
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
    v539: i64,
    v54: i64,
    v540: i64,
    v541: i64,
    v542: i64,
    v543: i64,
    v544: i64,
    v545: i64,
    v546: i64,
    v547: i64,
    v548: i64,
    v549: i64,
    v55: i64,
    v550: i64,
    v551: i64,
    v552: i64,
    v553: i64,
    v554: i64,
    v555: i64,
    v556: i64,
    v557: i64,
    v558: i128,
    v559: i64,
    v56: i64,
    v560: i128,
    v561: i64,
    v562: u64,
    v563: i64,
    v564: u64,
    v565: i64,
    v566: i128,
    v567: i128,
    v57: i64,
    v570: i128,
    v571: i128,
    v572: i128,
    v573: i64,
    v574: i128,
    v575: i64,
    v576: i128,
    v577: i64,
    v578: i128,
    v58: i64,
    v59: i64,
    v6: i64,
    v60: i64,
    v61: i64,
    v62: i64,
    v63: i32,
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
    v77: i64,
    v78: i64,
    v79: i64,
    v8: bool,
    v80: i64,
    v81: i64,
    v82: i64,
    v83: i64,
    v84: i64,
    v85: u32,
    v86: i64,
    v87: i64,
    v88: i64,
    v89: i64,
    v9: u64,
    v90: i64,
    v91: u64,
    v92: u64,
    v93: u64,
    v94: i64,
    v95: i64,
    v96: i64,
    v97: i64,
    v98: i64,
    v99: i64,
    _ret: i64,
}

// split-helper 1/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=0..40
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part0(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        0 => {
            // __m256i v349;
            // __m256i v357;
            // __m256i v386;
            // __m256i v407;
            // __m256i v409;
            // __m256i v426;
            // __m256i v427;
            // __m256i v428;
            // __m256i v429;
            // __m256i v451;
            // __m256i v452;
            // __m256i v453;
            // __m256i v454;
            // __m256i v455;
            // __m256i v457;
            // __m256i v458;
            // __m256i v568;
            // __m256i v569;
            l.v2 = ((l.a2 as i64) as u64);
            l.v4 = (((l.a2 as i64).wrapping_add(1072_i64)) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 1 } else { 5 });
        }
        1 => {
            l.v5 = ((l.a2 as i64).wrapping_add(1064_i64));
            l.v6 = malloc(&[((l.a2 as i64).wrapping_add(1072_i64))]);
            return Some(if (l.v6 == 0_i64) { 2 } else { 4 });
        }
        2 => {
            return Some(1033);
        }
        3 => {
            return Some(4);
        }
        4 => {
            l.v7 = l.v6;
            let _ = memcpy(&[l.v6, l.v5, (l.v4 as i64)]);
            return Some(6);
        }
        5 => {
            l.v7 = 1_i64;
            return Some(6);
        }
        6 => {
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1128_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v336 = ((l.v2 as i64) as u64);
            l.v529 = ((l.v4 as i64) as u64);
            l.v528 = l.v7;
            return Some(if ((l.v8 as i64) != 0_i64) { 7 } else { 12 });
        }
        7 => {
            l.v382 = -1_i64;
            l.v411 = -1_i64;
            l.v12 = (((l.v2 as i64).wrapping_add(2056_i64)) as i8);
            return Some(if (((l.v2 as i64).wrapping_add(1152_i64)) != -1_i64) { 8 } else { 10 });
        }
        8 => {
            return Some(30);
        }
        9 => {
            return Some(10);
        }
        10 => {
            return Some(17);
        }
        11 => {
            return Some(12);
        }
        12 => {
            l.v9 = ((l.v2 as i64) as u64);
            l.v2 = (((l.v2 as i64).wrapping_add(1144_i64)) as u64);
            return Some(if ((l.v2 as i64) == 0_i64) { 13 } else { 22 });
        }
        13 => {
            l.v382 = -1_i64;
            l.v440 = 1_i64;
            l.v411 = 0_i64;
            l.v2 = ((l.v9 as i64) as u64);
            l.v12 = (((l.v9 as i64).wrapping_add(2056_i64)) as i8);
            return Some(if (((l.v9 as i64).wrapping_add(1152_i64)) != -1_i64) { 14 } else { 16 });
        }
        14 => {
            return Some(30);
        }
        15 => {
            return Some(16);
        }
        16 => {
            return Some(17);
        }
        17 => {
            return Some(if (((l.v2 as i64).wrapping_add(1176_i64)) != -1_i64) { 18 } else { 20 });
        }
        18 => {
            return Some(44);
        }
        19 => {
            return Some(20);
        }
        20 => {
            return Some(35);
        }
        21 => {
            return Some(22);
        }
        22 => {
            l.v10 = ((l.v9 as i64).wrapping_add(1136_i64));
            l.v11 = malloc(&[(l.v2 as i64)]);
            return Some(if (l.v11 == 0_i64) { 23 } else { 26 });
        }
        23 => {
            return Some(24);
        }
        24 => {
            let _ = sub_16c973(&[1_i64, (l.v2 as i64)]);
            return Some(279);
        }
        25 => {
            return Some(26);
        }
        26 => {
            l.v382 = -1_i64;
            l.v440 = l.v11;
            l.v411 = (l.v2 as i64);
            let _ = memcpy(&[l.v11, l.v10, (l.v2 as i64)]);
            l.v2 = ((l.v336 as i64) as u64);
            l.v12 = (((l.v336 as i64).wrapping_add(2056_i64)) as i8);
            return Some(if (((l.v336 as i64).wrapping_add(1152_i64)) == -1_i64) { 27 } else { 29 });
        }
        27 => {
            return Some(17);
        }
        28 => {
            return Some(29);
        }
        29 => {
            return Some(30);
        }
        30 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1168_i64)) as u64);
            return Some(if ((l.v4 as i64) == 0_i64) { 31 } else { 37 });
        }
        31 => {
            l.v439 = 1_i64;
            l.v382 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1176_i64)) != -1_i64) { 32 } else { 34 });
        }
        32 => {
            return Some(44);
        }
        33 => {
            return Some(34);
        }
        34 => {
            return Some(35);
        }
        35 => {
            l.v4 = (-1_i64 as u64);
            return Some(51);
        }
        36 => {
            return Some(37);
        }
        37 => {
            l.v13 = ((l.v2 as i64).wrapping_add(1160_i64));
            l.v14 = malloc(&[((l.v2 as i64).wrapping_add(1168_i64))]);
            return Some(if (l.v14 == 0_i64) { 38 } else { 40 });
        }
        38 => {
            return Some(1033);
        }
        39 => {
            return Some(40);
        }
        _ => None,
    }
}

// split-helper 2/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=40..80
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part1(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        40 => {
            l.v439 = l.v14;
            l.v382 = (l.v4 as i64);
            let _ = memcpy(&[l.v14, l.v13, (l.v4 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(1176_i64)) == -1_i64) { 41 } else { 43 });
        }
        41 => {
            return Some(35);
        }
        42 => {
            return Some(43);
        }
        43 => {
            return Some(44);
        }
        44 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1192_i64)) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 45 } else { 49 });
        }
        45 => {
            l.v15 = ((l.v2 as i64).wrapping_add(1184_i64));
            l.v16 = malloc(&[((l.v2 as i64).wrapping_add(1192_i64))]);
            return Some(if (l.v16 == 0_i64) { 46 } else { 48 });
        }
        46 => {
            return Some(1033);
        }
        47 => {
            return Some(48);
        }
        48 => {
            l.v438 = l.v16;
            let _ = memcpy(&[l.v16, l.v15, (l.v4 as i64)]);
            return Some(50);
        }
        49 => {
            l.v438 = 1_i64;
            l.v4 = (0_i64 as u64);
            return Some(50);
        }
        50 => {
            return Some(51);
        }
        51 => {
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1200_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v527 = (l.a1 as i64);
            l.v341 = ((l.v12 as i64) as i8);
            l.v526 = ((l.v4 as i64) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 52 } else { 53 });
        }
        52 => {
            l.v410 = -1_i64;
            return Some(60);
        }
        53 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1216_i64)) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 54 } else { 58 });
        }
        54 => {
            l.v17 = ((l.v2 as i64).wrapping_add(1208_i64));
            l.v18 = malloc(&[((l.v2 as i64).wrapping_add(1216_i64))]);
            return Some(if (l.v18 == 0_i64) { 55 } else { 57 });
        }
        55 => {
            return Some(1033);
        }
        56 => {
            return Some(57);
        }
        57 => {
            l.v437 = l.v18;
            l.v410 = (l.v4 as i64);
            let _ = memcpy(&[l.v18, l.v17, (l.v4 as i64)]);
            return Some(59);
        }
        58 => {
            l.v437 = 1_i64;
            l.v410 = 0_i64;
            return Some(59);
        }
        59 => {
            return Some(60);
        }
        60 => {
            l.v525 = (l.v2 as i64);
            l.v524 = ((l.v2 as i64).wrapping_add(8_i64));
            l.v340 = (((l.v2 as i64).wrapping_add(2057_i64)) as i8);
            l.v523 = ((l.v2 as i64).wrapping_add(16_i64));
            l.v522 = ((l.v2 as i64).wrapping_add(24_i64));
            l.v521 = ((l.v2 as i64).wrapping_add(32_i64));
            l.v520 = ((l.v2 as i64).wrapping_add(40_i64));
            l.v19 = (((l.v2 as i64).wrapping_add(1808_i64)) as i8);
            return Some(match (l.v19 as i64) {
                0_i64 => 62, /* unrecovered variant at 0x6e9820 */
                1_i64 => 64, /* unrecovered variant at 0x6e9820 */
                2_i64 => 79, /* unrecovered variant at 0x6e9820 */
                3_i64 => 94, /* unrecovered variant at 0x6e9820 */
                4_i64 => 115, /* unrecovered variant at 0x6e9820 */
                5_i64 => 154, /* unrecovered variant at 0x6e9820 */
                _ => 176, /* unrecovered default arm at 0x6e9820 */
            });
        }
        61 => {
            return Some(62);
        }
        62 => {
            return Some(161);
        }
        63 => {
            return Some(64);
        }
        64 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1809_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v20 = (((l.v2 as i64).wrapping_add(1840_i64)) as i8);
            return Some(match (l.v20 as i64) {
                0_i64 => 66, /* unrecovered variant at 0x6e9820 */
                1_i64 => 68, /* unrecovered variant at 0x6e9820 */
                2_i64 => 70, /* unrecovered variant at 0x6e9820 */
                3_i64 => 72, /* unrecovered variant at 0x6e9820 */
                4_i64 => 74, /* unrecovered variant at 0x6e9820 */
                5_i64 => 76, /* unrecovered variant at 0x6e9820 */
                _ => 78, /* unrecovered default arm at 0x6e9820 */
            });
        }
        65 => {
            return Some(66);
        }
        66 => {
            return Some(138);
        }
        67 => {
            return Some(68);
        }
        68 => {
            return Some(120);
        }
        69 => {
            return Some(70);
        }
        70 => {
            return Some(122);
        }
        71 => {
            return Some(72);
        }
        72 => {
            return Some(124);
        }
        73 => {
            return Some(74);
        }
        74 => {
            return Some(129);
        }
        75 => {
            return Some(76);
        }
        76 => {
            return Some(131);
        }
        77 => {
            return Some(78);
        }
        78 => {
            return Some(79);
        }
        79 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1816_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v20 = (((l.v2 as i64).wrapping_add(1840_i64)) as i8);
            return Some(match (l.v20 as i64) {
                0_i64 => 81, /* unrecovered variant at 0x6e9820 */
                1_i64 => 83, /* unrecovered variant at 0x6e9820 */
                2_i64 => 85, /* unrecovered variant at 0x6e9820 */
                3_i64 => 87, /* unrecovered variant at 0x6e9820 */
                4_i64 => 89, /* unrecovered variant at 0x6e9820 */
                5_i64 => 91, /* unrecovered variant at 0x6e9820 */
                _ => 93, /* unrecovered default arm at 0x6e9820 */
            });
        }
        _ => None,
    }
}

// split-helper 3/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=80..120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part2(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        80 => {
            return Some(81);
        }
        81 => {
            return Some(138);
        }
        82 => {
            return Some(83);
        }
        83 => {
            return Some(120);
        }
        84 => {
            return Some(85);
        }
        85 => {
            return Some(122);
        }
        86 => {
            return Some(87);
        }
        87 => {
            return Some(124);
        }
        88 => {
            return Some(89);
        }
        89 => {
            return Some(129);
        }
        90 => {
            return Some(91);
        }
        91 => {
            return Some(131);
        }
        92 => {
            return Some(93);
        }
        93 => {
            return Some(94);
        }
        94 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1832_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 95 } else { 99 });
        }
        95 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1824_i64)) as u64);
            l.v22 = malloc(&[((l.v2 as i64).wrapping_add(1832_i64))]);
            return Some(if (l.v22 == 0_i64) { 96 } else { 98 });
        }
        96 => {
            return Some(1031);
        }
        97 => {
            return Some(98);
        }
        98 => {
            l.a1 = (l.v22 as u64);
            let _ = memcpy(&[l.v22, (l.v4 as i64), (l.v21 as i64)]);
            return Some(100);
        }
        99 => {
            l.a1 = (1_i64 as u64);
            return Some(100);
        }
        100 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v20 = (((l.v2 as i64).wrapping_add(1840_i64)) as i8);
            return Some(match (l.v20 as i64) {
                0_i64 => 102, /* unrecovered variant at 0x6e9820 */
                1_i64 => 104, /* unrecovered variant at 0x6e9820 */
                2_i64 => 106, /* unrecovered variant at 0x6e9820 */
                3_i64 => 108, /* unrecovered variant at 0x6e9820 */
                4_i64 => 110, /* unrecovered variant at 0x6e9820 */
                5_i64 => 112, /* unrecovered variant at 0x6e9820 */
                _ => 114, /* unrecovered default arm at 0x6e9820 */
            });
        }
        101 => {
            return Some(102);
        }
        102 => {
            return Some(138);
        }
        103 => {
            return Some(104);
        }
        104 => {
            return Some(120);
        }
        105 => {
            return Some(106);
        }
        106 => {
            return Some(122);
        }
        107 => {
            return Some(108);
        }
        108 => {
            return Some(124);
        }
        109 => {
            return Some(110);
        }
        110 => {
            return Some(129);
        }
        111 => {
            return Some(112);
        }
        112 => {
            return Some(131);
        }
        113 => {
            return Some(114);
        }
        114 => {
            return Some(115);
        }
        115 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1824_i64)), ((l.v2 as i64).wrapping_add(1832_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v20 = (((l.v2 as i64).wrapping_add(1840_i64)) as i8);
            return Some(match (l.v20 as i64) {
                0_i64 => 117, /* unrecovered variant at 0x6e9820 */
                1_i64 => 119, /* unrecovered variant at 0x6e9820 */
                2_i64 => 121, /* unrecovered variant at 0x6e9820 */
                3_i64 => 123, /* unrecovered variant at 0x6e9820 */
                4_i64 => 128, /* unrecovered variant at 0x6e9820 */
                5_i64 => 130, /* unrecovered variant at 0x6e9820 */
                _ => 153, /* unrecovered default arm at 0x6e9820 */
            });
        }
        116 => {
            return Some(117);
        }
        117 => {
            return Some(138);
        }
        118 => {
            return Some(119);
        }
        119 => {
            return Some(120);
        }
        _ => None,
    }
}

// split-helper 4/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=120..160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part3(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        120 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1841_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v20 as i64));
            l.v381 = ((l.v2 as i64).wrapping_add(48_i64));
            l.v380 = ((l.v2 as i64).wrapping_add(56_i64));
            l.v379 = ((l.v2 as i64).wrapping_add(64_i64));
            l.v378 = ((l.v2 as i64).wrapping_add(72_i64));
            let _ = JUMPOUT(&[7249259_i64]);
            return Some(121);
        }
        121 => {
            return Some(122);
        }
        122 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1848_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v20 as i64));
            l.v381 = ((l.v2 as i64).wrapping_add(48_i64));
            l.v380 = ((l.v2 as i64).wrapping_add(56_i64));
            l.v379 = ((l.v2 as i64).wrapping_add(64_i64));
            l.v378 = ((l.v2 as i64).wrapping_add(72_i64));
            let _ = JUMPOUT(&[7249482_i64]);
            return Some(123);
        }
        123 => {
            return Some(124);
        }
        124 => {
            return Some(if (((l.v2 as i64).wrapping_add(1864_i64)) != 0_i64) { 125 } else { 126 });
        }
        125 => {
            let _ = malloc(&[((l.v2 as i64).wrapping_add(1864_i64))]);
            let _ = JUMPOUT(&[7249541_i64]);
            return Some(126);
        }
        126 => {
            l._ret = l.result;
            return None;
        }
        127 => {
            return Some(128);
        }
        128 => {
            return Some(129);
        }
        129 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1856_i64)), ((l.v2 as i64).wrapping_add(1864_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v20 as i64));
            l.v381 = ((l.v2 as i64).wrapping_add(48_i64));
            l.v380 = ((l.v2 as i64).wrapping_add(56_i64));
            l.v379 = ((l.v2 as i64).wrapping_add(64_i64));
            l.v378 = ((l.v2 as i64).wrapping_add(72_i64));
            let _ = JUMPOUT(&[7249376_i64]);
            return Some(130);
        }
        130 => {
            return Some(131);
        }
        131 => {
            return Some(if (((l.v2 as i64).wrapping_add(1864_i64)) != 0_i64) { 132 } else { 136 });
        }
        132 => {
            l.v24 = ((l.v2 as i64).wrapping_add(1848_i64));
            return Some(if (l.v24 == 0_i64) { 133 } else { 135 });
        }
        133 => {
            return Some(1303);
        }
        134 => {
            return Some(135);
        }
        135 => {
            let _ = sub_613350(&[l.v561, l.v24, ((l.v2 as i64).wrapping_add(1856_i64))]);
            return Some(137);
        }
        136 => {
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            return Some(137);
        }
        137 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v561, 24_i64]);
            return Some(138);
        }
        138 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v20 as i64));
            l.v381 = ((l.v2 as i64).wrapping_add(48_i64));
            l.v380 = ((l.v2 as i64).wrapping_add(56_i64));
            l.v379 = ((l.v2 as i64).wrapping_add(64_i64));
            l.v378 = ((l.v2 as i64).wrapping_add(72_i64));
            l.v25 = (((l.v2 as i64).wrapping_add(1872_i64)) as i8);
            return Some(match (l.v25 as i64) {
                0_i64 => 140, /* unrecovered variant at 0x6e9820 */
                1_i64 => 142, /* unrecovered variant at 0x6e9820 */
                2_i64 => 144, /* unrecovered variant at 0x6e9820 */
                3_i64 => 146, /* unrecovered variant at 0x6e9820 */
                4_i64 => 148, /* unrecovered variant at 0x6e9820 */
                5_i64 => 150, /* unrecovered variant at 0x6e9820 */
                _ => 152, /* unrecovered default arm at 0x6e9820 */
            });
        }
        139 => {
            return Some(140);
        }
        140 => {
            return Some(203);
        }
        141 => {
            return Some(142);
        }
        142 => {
            return Some(181);
        }
        143 => {
            return Some(144);
        }
        144 => {
            return Some(183);
        }
        145 => {
            return Some(146);
        }
        146 => {
            return Some(185);
        }
        147 => {
            return Some(148);
        }
        148 => {
            return Some(194);
        }
        149 => {
            return Some(150);
        }
        150 => {
            return Some(196);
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
            return Some(if (((l.v2 as i64).wrapping_add(1832_i64)) != 0_i64) { 155 } else { 159 });
        }
        155 => {
            l.v23 = ((l.v2 as i64).wrapping_add(1816_i64));
            return Some(if (l.v23 == 0_i64) { 156 } else { 158 });
        }
        156 => {
            return Some(1303);
        }
        157 => {
            return Some(158);
        }
        158 => {
            let _ = sub_613350(&[l.v561, l.v23, ((l.v2 as i64).wrapping_add(1824_i64))]);
            return Some(160);
        }
        159 => {
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            return Some(160);
        }
        _ => None,
    }
}

// split-helper 5/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=160..200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part4(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        160 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v561, 24_i64]);
            return Some(161);
        }
        161 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v19 as i64));
            l.v20 = (((l.v2 as i64).wrapping_add(1840_i64)) as i8);
            return Some(match (l.v20 as i64) {
                0_i64 => 163, /* unrecovered variant at 0x6e9820 */
                1_i64 => 165, /* unrecovered variant at 0x6e9820 */
                2_i64 => 167, /* unrecovered variant at 0x6e9820 */
                3_i64 => 169, /* unrecovered variant at 0x6e9820 */
                4_i64 => 171, /* unrecovered variant at 0x6e9820 */
                5_i64 => 173, /* unrecovered variant at 0x6e9820 */
                _ => 175, /* unrecovered default arm at 0x6e9820 */
            });
        }
        162 => {
            return Some(163);
        }
        163 => {
            return Some(138);
        }
        164 => {
            return Some(165);
        }
        165 => {
            return Some(120);
        }
        166 => {
            return Some(167);
        }
        167 => {
            return Some(122);
        }
        168 => {
            return Some(169);
        }
        169 => {
            return Some(124);
        }
        170 => {
            return Some(171);
        }
        171 => {
            return Some(129);
        }
        172 => {
            return Some(173);
        }
        173 => {
            return Some(131);
        }
        174 => {
            return Some(175);
        }
        175 => {
            return Some(176);
        }
        176 => {
            l.a1 = (1_i64 as u64);
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1864_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v20 as i64));
            l.v381 = ((l.v2 as i64).wrapping_add(48_i64));
            l.v380 = ((l.v2 as i64).wrapping_add(56_i64));
            l.v379 = ((l.v2 as i64).wrapping_add(64_i64));
            l.v378 = ((l.v2 as i64).wrapping_add(72_i64));
            l.v25 = (((l.v2 as i64).wrapping_add(1872_i64)) as i8);
            return Some(match (l.v25 as i64) {
                0_i64 => 178, /* unrecovered variant at 0x6e9820 */
                1_i64 => 180, /* unrecovered variant at 0x6e9820 */
                2_i64 => 182, /* unrecovered variant at 0x6e9820 */
                3_i64 => 184, /* unrecovered variant at 0x6e9820 */
                4_i64 => 193, /* unrecovered variant at 0x6e9820 */
                5_i64 => 195, /* unrecovered variant at 0x6e9820 */
                _ => 218, /* unrecovered default arm at 0x6e9820 */
            });
        }
        177 => {
            return Some(178);
        }
        178 => {
            return Some(203);
        }
        179 => {
            return Some(180);
        }
        180 => {
            return Some(181);
        }
        181 => {
            let _ = JUMPOUT(&[7249904_i64]);
            return Some(182);
        }
        182 => {
            return Some(183);
        }
        183 => {
            let _ = JUMPOUT(&[7250018_i64]);
            return Some(184);
        }
        184 => {
            return Some(185);
        }
        185 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1896_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 186 } else { 190 });
        }
        186 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1888_i64)) as u64);
            l.v26 = malloc(&[((l.v2 as i64).wrapping_add(1896_i64))]);
            return Some(if (l.v26 == 0_i64) { 187 } else { 189 });
        }
        187 => {
            return Some(1031);
        }
        188 => {
            return Some(189);
        }
        189 => {
            l.a1 = (l.v26 as u64);
            let _ = memcpy(&[l.v26, (l.v4 as i64), (l.v21 as i64)]);
            return Some(191);
        }
        190 => {
            l.a1 = (1_i64 as u64);
            return Some(191);
        }
        191 => {
            return Some(218);
        }
        192 => {
            return Some(193);
        }
        193 => {
            return Some(194);
        }
        194 => {
            let _ = JUMPOUT(&[7249969_i64]);
            return Some(195);
        }
        195 => {
            return Some(196);
        }
        196 => {
            return Some(if (((l.v2 as i64).wrapping_add(1896_i64)) != 0_i64) { 197 } else { 201 });
        }
        197 => {
            l.v27 = ((l.v2 as i64).wrapping_add(1880_i64));
            return Some(if (l.v27 == 0_i64) { 198 } else { 200 });
        }
        198 => {
            return Some(1303);
        }
        199 => {
            return Some(200);
        }
        _ => None,
    }
}

// split-helper 6/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=200..240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part5(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        200 => {
            let _ = sub_613350(&[l.v561, l.v27, ((l.v2 as i64).wrapping_add(1888_i64))]);
            return Some(202);
        }
        201 => {
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            return Some(202);
        }
        202 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v561, 24_i64]);
            return Some(203);
        }
        203 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v25 as i64));
            l.v28 = (((l.v2 as i64).wrapping_add(1904_i64)) as i8);
            return Some(match (l.v28 as i64) {
                0_i64 => 205, /* unrecovered variant at 0x6e9820 */
                1_i64 => 207, /* unrecovered variant at 0x6e9820 */
                2_i64 => 209, /* unrecovered variant at 0x6e9820 */
                3_i64 => 211, /* unrecovered variant at 0x6e9820 */
                4_i64 => 213, /* unrecovered variant at 0x6e9820 */
                5_i64 => 215, /* unrecovered variant at 0x6e9820 */
                _ => 217, /* unrecovered default arm at 0x6e9820 */
            });
        }
        204 => {
            return Some(205);
        }
        205 => {
            return Some(248);
        }
        206 => {
            return Some(207);
        }
        207 => {
            return Some(223);
        }
        208 => {
            return Some(209);
        }
        209 => {
            return Some(226);
        }
        210 => {
            return Some(211);
        }
        211 => {
            return Some(229);
        }
        212 => {
            return Some(213);
        }
        213 => {
            return Some(238);
        }
        214 => {
            return Some(215);
        }
        215 => {
            return Some(241);
        }
        216 => {
            return Some(217);
        }
        217 => {
            return Some(218);
        }
        218 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v25 as i64));
            l.v28 = (((l.v2 as i64).wrapping_add(1904_i64)) as i8);
            return Some(match (l.v28 as i64) {
                0_i64 => 220, /* unrecovered variant at 0x6e9820 */
                1_i64 => 222, /* unrecovered variant at 0x6e9820 */
                2_i64 => 225, /* unrecovered variant at 0x6e9820 */
                3_i64 => 228, /* unrecovered variant at 0x6e9820 */
                4_i64 => 237, /* unrecovered variant at 0x6e9820 */
                5_i64 => 240, /* unrecovered variant at 0x6e9820 */
                _ => 1314, /* unrecovered default arm at 0x6e9820 */
            });
        }
        219 => {
            return Some(220);
        }
        220 => {
            return Some(248);
        }
        221 => {
            return Some(222);
        }
        222 => {
            return Some(223);
        }
        223 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1905_i64)));
            return Some(248);
        }
        224 => {
            return Some(225);
        }
        225 => {
            return Some(226);
        }
        226 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1912_i64)));
            return Some(248);
        }
        227 => {
            return Some(228);
        }
        228 => {
            return Some(229);
        }
        229 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1928_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 230 } else { 234 });
        }
        230 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1920_i64)) as u64);
            l.v29 = malloc(&[((l.v2 as i64).wrapping_add(1928_i64))]);
            return Some(if (l.v29 == 0_i64) { 231 } else { 233 });
        }
        231 => {
            return Some(1031);
        }
        232 => {
            return Some(233);
        }
        233 => {
            l.a1 = (l.v29 as u64);
            let _ = memcpy(&[l.v29, (l.v4 as i64), (l.v21 as i64)]);
            return Some(235);
        }
        234 => {
            l.a1 = (1_i64 as u64);
            return Some(235);
        }
        235 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(248);
        }
        236 => {
            return Some(237);
        }
        237 => {
            return Some(238);
        }
        238 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1920_i64)), ((l.v2 as i64).wrapping_add(1928_i64))]);
            return Some(248);
        }
        239 => {
            return Some(240);
        }
        _ => None,
    }
}

// split-helper 7/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=240..280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part6(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        240 => {
            return Some(241);
        }
        241 => {
            return Some(if (((l.v2 as i64).wrapping_add(1928_i64)) != 0_i64) { 242 } else { 246 });
        }
        242 => {
            l.v30 = ((l.v2 as i64).wrapping_add(1912_i64));
            return Some(if (l.v30 == 0_i64) { 243 } else { 245 });
        }
        243 => {
            return Some(1303);
        }
        244 => {
            return Some(245);
        }
        245 => {
            let _ = sub_613350(&[l.v561, l.v30, ((l.v2 as i64).wrapping_add(1920_i64))]);
            return Some(247);
        }
        246 => {
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            return Some(247);
        }
        247 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), l.v561, 24_i64]);
            return Some(248);
        }
        248 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v28 as i64));
            l.v519 = ((l.v2 as i64).wrapping_add(80_i64));
            l.v518 = ((l.v2 as i64).wrapping_add(88_i64));
            l.v383 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1224_i64)) == -1_i64) { 249 } else { 254 });
        }
        249 => {
            l.v389 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1248_i64)) != -1_i64) { 250 } else { 252 });
        }
        250 => {
            return Some(271);
        }
        251 => {
            return Some(252);
        }
        252 => {
            return Some(259);
        }
        253 => {
            return Some(254);
        }
        254 => {
            l.v31 = ((l.v2 as i64).wrapping_add(1240_i64));
            return Some(if (l.v31 == 0_i64) { 255 } else { 264 });
        }
        255 => {
            l.v436 = 8_i64;
            l.v389 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1248_i64)) != -1_i64) { 256 } else { 258 });
        }
        256 => {
            return Some(271);
        }
        257 => {
            return Some(258);
        }
        258 => {
            return Some(259);
        }
        259 => {
            l.v445 = ((l.v2 as i64).wrapping_add(1096_i64));
            l.v40 = l.v445;
            return Some(if (l.v445 != 0_i64) { 260 } else { 262 });
        }
        260 => {
            return Some(590);
        }
        261 => {
            return Some(262);
        }
        262 => {
            return Some(295);
        }
        263 => {
            return Some(264);
        }
        264 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1232_i64)) as u64);
            l.v389 = ((l.v2 as i64).wrapping_add(1240_i64));
            l.v21 = ((8_i64.wrapping_mul(l.v31)) as u64);
            l.v32 = malloc(&[(8_i64.wrapping_mul(l.v31))]);
            return Some(if (l.v32 == 0_i64) { 265 } else { 267 });
        }
        265 => {
            return Some(1032);
        }
        266 => {
            return Some(267);
        }
        267 => {
            l.v436 = l.v32;
            let _ = memcpy(&[l.v32, (l.a1 as i64), (l.v21 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(1248_i64)) == -1_i64) { 268 } else { 270 });
        }
        268 => {
            return Some(259);
        }
        269 => {
            return Some(270);
        }
        270 => {
            return Some(271);
        }
        271 => {
            l.v33 = ((l.v2 as i64).wrapping_add(1264_i64));
            return Some(if (l.v33 == 0_i64) { 272 } else { 277 });
        }
        272 => {
            l.v415 = 0_i64;
            l.v383 = 0_i64;
            l.v445 = ((l.v2 as i64).wrapping_add(1096_i64));
            l.v40 = l.v445;
            return Some(if (l.v445 != 0_i64) { 273 } else { 275 });
        }
        273 => {
            return Some(590);
        }
        274 => {
            return Some(275);
        }
        275 => {
            return Some(295);
        }
        276 => {
            return Some(277);
        }
        277 => {
            l.v34 = ((l.v2 as i64).wrapping_add(1256_i64));
            l.v383 = l.v33;
            let _ = ((l.v334 as i64), (24_i64.wrapping_mul(l.v33)));
            l.v415 = malloc(&[(24_i64.wrapping_mul(l.v33))]);
            return Some(if (l.v415 == 0_i64) { 278 } else { 282 });
        }
        278 => {
            return Some(279);
        }
        279 => {
            let _ = sub_16c973(&[8_i64, (l.v334 as i64)]);
            return Some(280);
        }
        _ => None,
    }
}

// split-helper 8/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=280..320
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part7(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        280 => {
            let _ = sub_16c973(&[8_i64, (l.v4 as i64)]);
            return Some(400);
        }
        281 => {
            return Some(282);
        }
        282 => {
            l.v35 = 0_i64;
            l.v36 = 0_i64;
            return Some(283);
        }
        283 => {
            return Some(if ((l.v334 as i64) == l.v35) { 284 } else { 286 });
        }
        284 => {
            return Some(293);
        }
        285 => {
            return Some(286);
        }
        286 => {
            l.a1 = ((l.v34.wrapping_add(16_i64)) as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 287 } else { 291 });
        }
        287 => {
            l.v38 = (l.v34.wrapping_add(8_i64));
            l.v39 = malloc(&[(l.v34.wrapping_add(16_i64))]);
            return Some(if (l.v39 == 0_i64) { 288 } else { 290 });
        }
        288 => {
            return Some(1035);
        }
        289 => {
            return Some(290);
        }
        290 => {
            l.v4 = (l.v39 as u64);
            let _ = memcpy(&[l.v39, l.v38, (l.a1 as i64)]);
            return Some(292);
        }
        291 => {
            l.v4 = (1_i64 as u64);
            return Some(292);
        }
        292 => {
            l.v36 = (l.v36 as i64).wrapping_add(1_i64) as i64;
            l.v34 = (l.v34 as i64).wrapping_add(24_i64);
            l.v37 = l.v415;
            let _ = ((l.v415.wrapping_add(l.v35)), (l.a1 as i64));
            let _ = ((l.v37.wrapping_add((l.v35.wrapping_add(8_i64)))), (l.v4 as i64));
            let _ = ((l.v37.wrapping_add((l.v35.wrapping_add(16_i64)))), (l.a1 as i64));
            l.v35 = (l.v35 as i64).wrapping_add(24_i64);
            return Some(if (l.v383 != l.v36) { 283 } else { 293 });
        }
        293 => {
            l.v2 = ((l.v336 as i64) as u64);
            l.v445 = ((l.v336 as i64).wrapping_add(1096_i64));
            l.v40 = l.v445;
            return Some(if (l.v445 == 0_i64) { 294 } else { 589 });
        }
        294 => {
            return Some(295);
        }
        295 => {
            l.v416 = 0_i64;
            l.v448 = ((l.v2 as i64).wrapping_add(512_i64));
            return Some(if (l.v448 == -1_i64) { 296 } else { 298 });
        }
        296 => {
            return Some(827);
        }
        297 => {
            return Some(298);
        }
        298 => {
            return Some(299);
        }
        299 => {
            return Some(if (((l.v2 as i64).wrapping_add(792_i64)) == -1_i64) { 300 } else { 304 });
        }
        300 => {
            l.v388 = -1_i64;
            return Some(if (l.v448 == 2_i64) { 301 } else { 303 });
        }
        301 => {
            return Some(310);
        }
        302 => {
            return Some(303);
        }
        303 => {
            return Some(321);
        }
        304 => {
            l.v87 = ((l.v2 as i64).wrapping_add(808_i64));
            return Some(if (l.v87 != 0_i64) { 305 } else { 316 });
        }
        305 => {
            l.a1 = (((l.v2 as i64).wrapping_add(800_i64)) as u64);
            l.v388 = ((l.v2 as i64).wrapping_add(808_i64));
            l.v21 = ((8_i64.wrapping_mul(l.v87)) as u64);
            l.v88 = malloc(&[(8_i64.wrapping_mul(l.v87))]);
            return Some(if (l.v88 == 0_i64) { 306 } else { 308 });
        }
        306 => {
            return Some(1032);
        }
        307 => {
            return Some(308);
        }
        308 => {
            l.v432 = l.v88;
            let _ = memcpy(&[l.v88, (l.a1 as i64), (l.v21 as i64)]);
            return Some(if (l.v448 == 2_i64) { 309 } else { 315 });
        }
        309 => {
            return Some(310);
        }
        310 => {
            l.v447 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(816_i64)) != -1_i64) { 311 } else { 313 });
        }
        311 => {
            return Some(323);
        }
        312 => {
            return Some(313);
        }
        313 => {
            return Some(584);
        }
        314 => {
            return Some(315);
        }
        315 => {
            return Some(320);
        }
        316 => {
            l.v432 = 8_i64;
            l.v388 = 0_i64;
            return Some(if (l.v448 == 2_i64) { 317 } else { 319 });
        }
        317 => {
            return Some(310);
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

// split-helper 9/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=320..360
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part8(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_18abd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        320 => {
            return Some(321);
        }
        321 => {
            l.v488 = ((l.v2 as i64).wrapping_add(520_i64));
            l.v489 = ((l.v2 as i64).wrapping_add(528_i64));
            l.v490 = ((l.v2 as i64).wrapping_add(536_i64));
            l.v491 = ((l.v2 as i64).wrapping_add(544_i64));
            l.v487 = ((l.v2 as i64).wrapping_add(552_i64));
            l.v486 = ((l.v2 as i64).wrapping_add(560_i64));
            l.v485 = ((l.v2 as i64).wrapping_add(568_i64));
            l.v484 = ((l.v2 as i64).wrapping_add(576_i64));
            l.v483 = ((l.v2 as i64).wrapping_add(584_i64));
            l.v482 = ((l.v2 as i64).wrapping_add(592_i64));
            l.v481 = ((l.v2 as i64).wrapping_add(600_i64));
            l.v480 = ((l.v2 as i64).wrapping_add(608_i64));
            l.v479 = ((l.v2 as i64).wrapping_add(616_i64));
            l.v337 = (((l.v2 as i64).wrapping_add(784_i64)) as i8);
            l.v478 = ((l.v2 as i64).wrapping_add(624_i64));
            l.v477 = ((l.v2 as i64).wrapping_add(632_i64));
            l.v476 = ((l.v2 as i64).wrapping_add(640_i64));
            l.v475 = ((l.v2 as i64).wrapping_add(648_i64));
            l.v474 = ((l.v2 as i64).wrapping_add(656_i64));
            l.v473 = ((l.v2 as i64).wrapping_add(664_i64));
            l.v472 = ((l.v2 as i64).wrapping_add(672_i64));
            l.v471 = ((l.v2 as i64).wrapping_add(680_i64));
            l.v470 = ((l.v2 as i64).wrapping_add(688_i64));
            l.v469 = ((l.v2 as i64).wrapping_add(696_i64));
            l.v468 = ((l.v2 as i64).wrapping_add(704_i64));
            l.v467 = ((l.v2 as i64).wrapping_add(712_i64));
            l.v466 = ((l.v2 as i64).wrapping_add(720_i64));
            l.v465 = ((l.v2 as i64).wrapping_add(728_i64));
            l.v464 = ((l.v2 as i64).wrapping_add(736_i64));
            l.v463 = ((l.v2 as i64).wrapping_add(744_i64));
            l.v461 = ((l.v2 as i64).wrapping_add(760_i64));
            l.v462 = ((l.v2 as i64).wrapping_add(752_i64));
            l.v460 = ((l.v2 as i64).wrapping_add(768_i64));
            l.v459 = ((l.v2 as i64).wrapping_add(776_i64));
            l.v447 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(816_i64)) != -1_i64) { 322 } else { 583 });
        }
        322 => {
            return Some(323);
        }
        323 => {
            let _ = ((l.v561.wrapping_add(5_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v561.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            let _ = sub_6f0e10(&[(l.v561.wrapping_add(3_i64)), ((l.v2 as i64).wrapping_add(840_i64))]);
            l.v90 = (l.v561.wrapping_add(0_i64));
            l.v91 = ((l.v561.wrapping_add(2_i64)) as u64);
            l.v92 = (((l.v2 as i64).wrapping_add(832_i64)) as u64);
            return Some(if ((l.v561.wrapping_add(0_i64)) < (l.v92 as i64)) { 324 } else { 352 });
        }
        324 => {
            l.v93 = (((l.v92 as i64).wrapping_sub((l.v561.wrapping_add(2_i64)))) as u64);
            l.v94 = 115292150460684697_i64;
            return Some(if (((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64)))) < 0_i64) { 325 } else { 326 });
        }
        325 => {
            l.v94 = ((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64))));
            return Some(326);
        }
        326 => {
            l.v4 = (((l.v561.wrapping_add(0_i64)).wrapping_sub((l.v561.wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v94.wrapping_sub((l.v561.wrapping_add(2_i64)))) <= (l.v93 as i64)) { 327 } else { 331 });
        }
        327 => {
            l.v91 = ((l.v561.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v93 as i64) > (l.v4 as i64)) { 328 } else { 330 });
        }
        328 => {
            return Some(342);
        }
        329 => {
            return Some(330);
        }
        330 => {
            return Some(351);
        }
        331 => {
            return Some(if ((l.v94.wrapping_sub((l.v561.wrapping_add(2_i64)))) <= (l.v4 as i64)) { 332 } else { 334 });
        }
        332 => {
            l.v91 = ((l.v561.wrapping_add(2_i64)) as u64);
            return Some(353);
        }
        333 => {
            return Some(334);
        }
        334 => {
            let _ = ((l.v334 as i64), (l.v561.wrapping_add(2_i64)));
            return Some(if (((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64)))) >= (l.v561.wrapping_add(2_i64))) { 335 } else { 340 });
        }
        335 => {
            let _ = sub_18abd0(&[l.v365, (l.v561.wrapping_add(0_i64)), (l.v561.wrapping_add(1_i64)), l.v94, 8_i64, 80_i64]);
            return Some(if ((((l.v365.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 336 } else { 339 });
        }
        336 => {
            l.v95 = (l.v365.wrapping_add(1_i64));
            return Some(337);
        }
        337 => {
            let _ = ((l.v561.wrapping_add(1_i64)), l.v95);
            let _ = ((l.v561.wrapping_add(0_i64)), l.v94);
            l.v90 = l.v94;
            l.v91 = ((l.v334 as i64) as u64);
            return Some(353);
        }
        338 => {
            return Some(339);
        }
        339 => {
            return Some(340);
        }
        340 => {
            l.v91 = ((l.v334 as i64) as u64);
            return Some(if ((l.v93 as i64) > (l.v4 as i64)) { 341 } else { 350 });
        }
        341 => {
            return Some(342);
        }
        342 => {
            return Some(if ((l.v92 as i64) < (l.v91 as i64)) { 343 } else { 345 });
        }
        343 => {
            return Some(403);
        }
        344 => {
            return Some(345);
        }
        345 => {
            let _ = ((l.v334 as i64), (l.v91 as i64));
            let _ = sub_18abd0(&[l.v365, l.v90, (l.v561.wrapping_add(1_i64)), (l.v92 as i64), 8_i64, 80_i64]);
            return Some(if ((((l.v365.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 346 } else { 348 });
        }
        346 => {
            return Some(400);
        }
        347 => {
            return Some(348);
        }
        348 => {
            l.v95 = (l.v365.wrapping_add(1_i64));
            l.v94 = (l.v92 as i64);
            return Some(337);
        }
        349 => {
            return Some(350);
        }
        350 => {
            return Some(351);
        }
        351 => {
            return Some(352);
        }
        352 => {
            return Some(353);
        }
        353 => {
            l.v318 = ((l.v92 as i64) as u64);
            l.v326 = ((l.v2 as i64).wrapping_add(824_i64));
            return Some(if ((l.v92 as i64) <= (l.v91 as i64)) { 354 } else { 565 });
        }
        354 => {
            let _ = ((l.v561.wrapping_add(2_i64)), (l.v92 as i64));
            l.v321 = ((l.v561.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v92 as i64) != (l.v91 as i64)) { 355 } else { 360 });
        }
        355 => {
            l.v98 = ((80_i64.wrapping_mul((l.v92 as i64))).wrapping_add(((l.v561.wrapping_add(1_i64)).wrapping_add(56_i64))));
            l.v4 = (0_i64 as u64);
            return Some(356);
        }
        356 => {
            return Some(if ((l.v98.wrapping_sub(1_i64)) != 0_i64) { 357 } else { 358 });
        }
        357 => {
            return Some(358);
        }
        358 => {
            l.v91 = (l.v91 as i64).wrapping_sub(1_i64) as u64;
            l.v98 = (l.v98 as i64).wrapping_add(10_i64);
            return Some(if ((l.v92 as i64) != (l.v91 as i64)) { 356 } else { 359 });
        }
        359 => {
            return Some(360);
        }
        _ => None,
    }
}

// split-helper 10/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=360..400
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part9(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18abd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        360 => {
            let _ = ((l.v334 as i64), (l.v92 as i64));
            return Some(if ((l.v92 as i64) == 0_i64) { 361 } else { 564 });
        }
        361 => {
            return Some(362);
        }
        362 => {
            l.v109 = ((l.v318 as i64) as u64);
            l.a1 = ((l.v334 as i64) as u64);
            l.v110 = (l.v334 as i64);
            l.v111 = ((l.v321 as i64) as u64);
            return Some(if (((l.v318 as i64).wrapping_sub((l.v334 as i64))) > (l.v90.wrapping_sub((l.v334 as i64)))) { 363 } else { 364 });
        }
        363 => {
            let _ = sub_18ae00(&[l.v561, (l.v334 as i64), ((l.v318 as i64).wrapping_sub((l.v334 as i64))), 8_i64, 80_i64]);
            l.v111 = ((l.v561.wrapping_add(1_i64)) as u64);
            l.v110 = (l.v561.wrapping_add(2_i64));
            return Some(364);
        }
        364 => {
            l.v317 = ((l.v334 as i64).wrapping_sub((l.v318 as i64)));
            return Some(if ((l.v334 as i64) != (l.v109 as i64)) { 365 } else { 374 });
        }
        365 => {
            l.v112 = ((80_i64.wrapping_mul((l.v334 as i64))).wrapping_add(l.v326));
            l.v327 = l.v110;
            l.v113 = (((80_i64.wrapping_mul(l.v110)).wrapping_add((l.v111 as i64))) as u64);
            l.v114 = 64_i64;
            l.v115 = 0_i64;
            l.v321 = ((l.v113 as i64) as u64);
            return Some(366);
        }
        366 => {
            l.v21 = ((l.v112.wrapping_add(l.v114)) as u64);
            l.v121 = ((l.v112.wrapping_add(l.v114)) as i128);
            return Some(if ((l.v21 as i64) != 0_i64) { 367 } else { 371 });
        }
        367 => {
            l.v334 = ((l.v112.wrapping_add(l.v114)) as i128);
            l.v122 = l.v112;
            l.v4 = ((l.v112.wrapping_add((l.v114.wrapping_sub(8_i64)))) as u64);
            l.v123 = malloc(&[(l.v21 as i64)]);
            return Some(if (l.v123 == 0_i64) { 368 } else { 370 });
        }
        368 => {
            return Some(1031);
        }
        369 => {
            return Some(370);
        }
        370 => {
            l.a1 = (l.v123 as u64);
            let _ = memcpy(&[l.v123, (l.v4 as i64), (l.v21 as i64)]);
            l.v112 = l.v122;
            l.v113 = ((l.v321 as i64) as u64);
            l.v121 = ((l.v334 as i64) as i128);
            return Some(372);
        }
        371 => {
            l.a1 = (1_i64 as u64);
            return Some(372);
        }
        372 => {
            l.v116 = (l.v112.wrapping_add((l.v114.wrapping_sub(56_i64))));
            l.v117 = (l.v112.wrapping_add((l.v114.wrapping_sub(48_i64))));
            l.v118 = (l.v112.wrapping_add((l.v114.wrapping_sub(40_i64))));
            l.v119 = (l.v112.wrapping_add((l.v114.wrapping_sub(32_i64))));
            l.v120 = (l.v112.wrapping_add((l.v114.wrapping_sub(24_i64))));
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(64_i64)))), (l.v112.wrapping_add((l.v114.wrapping_sub(64_i64)))));
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(56_i64)))), l.v116);
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(48_i64)))), l.v117);
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(40_i64)))), l.v118);
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(32_i64)))), l.v119);
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(24_i64)))), l.v120);
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(16_i64)))), (l.v21 as i64));
            let _ = (((l.v113 as i64).wrapping_add((l.v114.wrapping_sub(8_i64)))), (l.a1 as i64));
            let _ = (((l.v113 as i64).wrapping_add(l.v114)), (l.v121 as i64));
            l.v115 = (l.v115 as i64).wrapping_sub(1_i64) as i64;
            l.v114 = (l.v114 as i64).wrapping_add(80_i64);
            return Some(if (l.v317 != l.v115) { 366 } else { 373 });
        }
        373 => {
            l.v110 = (l.v327.wrapping_sub(l.v115));
            return Some(374);
        }
        374 => {
            l.v2 = ((l.v336 as i64) as u64);
            let _ = ((l.v561.wrapping_add(2_i64)), l.v110);
            l.v435 = (l.v561.wrapping_add(0_i64));
            let _ = (0_i64, (l.v561.wrapping_add(1_i64)));
            l.v408 = ((l.v561.wrapping_add(5_i64)) as i128);
            l.v567 = (((l.v336 as i64).wrapping_add(872_i64)) as i128);
            return Some(if (((l.v336 as i64).wrapping_add(888_i64)) != -1_i64) { 375 } else { 558 });
        }
        375 => {
            return Some(376);
        }
        376 => {
            let _ = ((l.v561.wrapping_add(5_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v561.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v561.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v561.wrapping_add(2_i64)), 0_i64);
            let _ = sub_6f0e10(&[(l.v561.wrapping_add(3_i64)), ((l.v2 as i64).wrapping_add(912_i64))]);
            l.v124 = (l.v561.wrapping_add(0_i64));
            l.v125 = ((l.v561.wrapping_add(2_i64)) as u64);
            l.v126 = (((l.v2 as i64).wrapping_add(904_i64)) as u64);
            return Some(if ((l.v561.wrapping_add(0_i64)) < (l.v126 as i64)) { 377 } else { 407 });
        }
        377 => {
            l.v127 = (((l.v126 as i64).wrapping_sub((l.v561.wrapping_add(2_i64)))) as u64);
            l.v128 = 96076792050570581_i64;
            return Some(if (((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64)))) < 0_i64) { 378 } else { 379 });
        }
        378 => {
            l.v128 = ((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64))));
            return Some(379);
        }
        379 => {
            l.v4 = (((l.v561.wrapping_add(0_i64)).wrapping_sub((l.v561.wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v128.wrapping_sub((l.v561.wrapping_add(2_i64)))) <= (l.v127 as i64)) { 380 } else { 384 });
        }
        380 => {
            l.v125 = ((l.v561.wrapping_add(2_i64)) as u64);
            return Some(if ((l.v127 as i64) > (l.v4 as i64)) { 381 } else { 383 });
        }
        381 => {
            return Some(394);
        }
        382 => {
            return Some(383);
        }
        383 => {
            return Some(406);
        }
        384 => {
            return Some(if ((l.v128.wrapping_sub((l.v561.wrapping_add(2_i64)))) <= (l.v4 as i64)) { 385 } else { 387 });
        }
        385 => {
            l.v125 = ((l.v561.wrapping_add(2_i64)) as u64);
            return Some(408);
        }
        386 => {
            return Some(387);
        }
        387 => {
            let _ = ((l.v334 as i64), (l.v561.wrapping_add(2_i64)));
            return Some(if (((l.v561.wrapping_add(6_i64)).wrapping_add((l.v561.wrapping_add(5_i64)))) >= (l.v561.wrapping_add(2_i64))) { 388 } else { 392 });
        }
        388 => {
            let _ = sub_18abd0(&[l.v365, (l.v561.wrapping_add(0_i64)), (l.v561.wrapping_add(1_i64)), l.v128, 8_i64, 96_i64]);
            return Some(if ((((l.v365.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 389 } else { 391 });
        }
        389 => {
            l.v129 = (l.v365.wrapping_add(1_i64));
            return Some(397);
        }
        390 => {
            return Some(391);
        }
        391 => {
            return Some(392);
        }
        392 => {
            l.v125 = ((l.v334 as i64) as u64);
            return Some(if ((l.v127 as i64) > (l.v4 as i64)) { 393 } else { 405 });
        }
        393 => {
            return Some(394);
        }
        394 => {
            return Some(if ((l.v126 as i64) >= (l.v125 as i64)) { 395 } else { 402 });
        }
        395 => {
            let _ = ((l.v334 as i64), (l.v125 as i64));
            let _ = sub_18abd0(&[l.v365, l.v124, (l.v561.wrapping_add(1_i64)), (l.v126 as i64), 8_i64, 96_i64]);
            return Some(if ((((l.v365.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 396 } else { 399 });
        }
        396 => {
            l.v129 = (l.v365.wrapping_add(1_i64));
            l.v128 = (l.v126 as i64);
            return Some(397);
        }
        397 => {
            let _ = ((l.v561.wrapping_add(1_i64)), l.v129);
            let _ = ((l.v561.wrapping_add(0_i64)), l.v128);
            l.v124 = l.v128;
            l.v125 = ((l.v334 as i64) as u64);
            return Some(408);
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

// split-helper 11/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=400..440
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part10(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        400 => {
            let _ = sub_16c973(&[(l.v365.wrapping_add(1_i64)), (l.v365.wrapping_add(2_i64))]);
            return Some(469);
        }
        401 => {
            return Some(402);
        }
        402 => {
            return Some(403);
        }
        403 => {
            let _ = sub_16c973(&[0_i64, l.v89]);
            return Some(24);
        }
        404 => {
            return Some(405);
        }
        405 => {
            return Some(406);
        }
        406 => {
            return Some(407);
        }
        407 => {
            return Some(408);
        }
        408 => {
            l.v319 = ((l.v126 as i64) as u64);
            l.v328 = ((l.v2 as i64).wrapping_add(896_i64));
            return Some(if ((l.v126 as i64) <= (l.v125 as i64)) { 409 } else { 540 });
        }
        409 => {
            let _ = ((l.v561.wrapping_add(2_i64)), (l.v126 as i64));
            l.v321 = ((l.v561.wrapping_add(1_i64)) as u64);
            return Some(if ((l.v126 as i64) != (l.v125 as i64)) { 410 } else { 415 });
        }
        410 => {
            l.v132 = ((96_i64.wrapping_mul((l.v126 as i64))).wrapping_add(((l.v561.wrapping_add(1_i64)).wrapping_add(72_i64))));
            l.v4 = (0_i64 as u64);
            return Some(411);
        }
        411 => {
            return Some(if ((l.v132.wrapping_sub(1_i64)) != 0_i64) { 412 } else { 413 });
        }
        412 => {
            return Some(413);
        }
        413 => {
            l.v125 = (l.v125 as i64).wrapping_sub(1_i64) as u64;
            l.v132 = (l.v132 as i64).wrapping_add(12_i64);
            return Some(if ((l.v126 as i64) != (l.v125 as i64)) { 411 } else { 414 });
        }
        414 => {
            return Some(415);
        }
        415 => {
            let _ = ((l.v334 as i64), (l.v126 as i64));
            return Some(if ((l.v126 as i64) == 0_i64) { 416 } else { 539 });
        }
        416 => {
            return Some(417);
        }
        417 => {
            l.v145 = ((l.v319 as i64) as u64);
            l.a1 = ((l.v334 as i64) as u64);
            l.v146 = (l.v334 as i64);
            l.v147 = ((l.v321 as i64) as u64);
            return Some(if (((l.v319 as i64).wrapping_sub((l.v334 as i64))) > (l.v124.wrapping_sub((l.v334 as i64)))) { 418 } else { 419 });
        }
        418 => {
            let _ = sub_18ae00(&[l.v561, (l.v334 as i64), ((l.v319 as i64).wrapping_sub((l.v334 as i64))), 8_i64, 96_i64]);
            l.v147 = ((l.v561.wrapping_add(1_i64)) as u64);
            l.v146 = (l.v561.wrapping_add(2_i64));
            return Some(419);
        }
        419 => {
            l.v317 = ((l.v334 as i64).wrapping_sub((l.v319 as i64)));
            return Some(if ((l.v334 as i64) != (l.v145 as i64)) { 420 } else { 429 });
        }
        420 => {
            l.v148 = ((96_i64.wrapping_mul((l.v334 as i64))).wrapping_add(l.v328));
            l.v329 = l.v146;
            l.v149 = (((96_i64.wrapping_mul(l.v146)).wrapping_add((l.v147 as i64))) as u64);
            l.v150 = 80_i64;
            l.v151 = 0_i64;
            l.v321 = ((l.v149 as i64) as u64);
            return Some(421);
        }
        421 => {
            l.v21 = ((l.v148.wrapping_add(l.v150)) as u64);
            l.v159 = ((l.v148.wrapping_add(l.v150)) as i128);
            return Some(if ((l.v21 as i64) != 0_i64) { 422 } else { 426 });
        }
        422 => {
            l.v334 = ((l.v148.wrapping_add(l.v150)) as i128);
            l.v160 = l.v148;
            l.v4 = ((l.v148.wrapping_add((l.v150.wrapping_sub(8_i64)))) as u64);
            l.v161 = malloc(&[(l.v21 as i64)]);
            return Some(if (l.v161 == 0_i64) { 423 } else { 425 });
        }
        423 => {
            return Some(1031);
        }
        424 => {
            return Some(425);
        }
        425 => {
            l.a1 = (l.v161 as u64);
            let _ = memcpy(&[l.v161, (l.v4 as i64), (l.v21 as i64)]);
            l.v148 = l.v160;
            l.v149 = ((l.v321 as i64) as u64);
            l.v159 = ((l.v334 as i64) as i128);
            return Some(427);
        }
        426 => {
            l.a1 = (1_i64 as u64);
            return Some(427);
        }
        427 => {
            l.v152 = (l.v148.wrapping_add((l.v150.wrapping_sub(72_i64))));
            l.v153 = (l.v148.wrapping_add((l.v150.wrapping_sub(64_i64))));
            l.v154 = (l.v148.wrapping_add((l.v150.wrapping_sub(56_i64))));
            l.v155 = (l.v148.wrapping_add((l.v150.wrapping_sub(48_i64))));
            l.v156 = (l.v148.wrapping_add((l.v150.wrapping_sub(40_i64))));
            l.v157 = (l.v148.wrapping_add((l.v150.wrapping_sub(32_i64))));
            l.v158 = (l.v148.wrapping_add((l.v150.wrapping_sub(24_i64))));
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(80_i64)))), (l.v148.wrapping_add((l.v150.wrapping_sub(80_i64)))));
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(72_i64)))), l.v152);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(64_i64)))), l.v153);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(56_i64)))), l.v154);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(48_i64)))), l.v155);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(40_i64)))), l.v156);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(32_i64)))), l.v157);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(24_i64)))), l.v158);
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(16_i64)))), (l.v21 as i64));
            let _ = (((l.v149 as i64).wrapping_add((l.v150.wrapping_sub(8_i64)))), (l.a1 as i64));
            let _ = (((l.v149 as i64).wrapping_add(l.v150)), (l.v159 as i64));
            l.v151 = (l.v151 as i64).wrapping_sub(1_i64) as i64;
            l.v150 = (l.v150 as i64).wrapping_add(96_i64);
            return Some(if (l.v317 != l.v151) { 421 } else { 428 });
        }
        428 => {
            l.v146 = (l.v329.wrapping_sub(l.v151));
            return Some(429);
        }
        429 => {
            l.v2 = ((l.v336 as i64) as u64);
            let _ = ((l.v561.wrapping_add(2_i64)), l.v146);
            l.v447 = (l.v561.wrapping_add(0_i64));
            let _ = (0_i64, (l.v561.wrapping_add(1_i64)));
            l.v358 = ((l.v561.wrapping_add(5_i64)) as i128);
            l.v566 = (((l.v336 as i64).wrapping_add(944_i64)) as i128);
            l.v446 = -1_i64;
            return Some(if (((l.v336 as i64).wrapping_add(960_i64)) != -1_i64) { 430 } else { 533 });
        }
        430 => {
            return Some(431);
        }
        431 => {
            l.v162 = ((l.v2 as i64).wrapping_add(976_i64));
            return Some(if (l.v162 != 0_i64) { 432 } else { 439 });
        }
        432 => {
            l.a1 = (((l.v2 as i64).wrapping_add(968_i64)) as u64);
            l.v387 = ((l.v2 as i64).wrapping_add(976_i64));
            l.v21 = ((8_i64.wrapping_mul(l.v162)) as u64);
            l.v163 = malloc(&[(8_i64.wrapping_mul(l.v162))]);
            return Some(if (l.v163 == 0_i64) { 433 } else { 435 });
        }
        433 => {
            return Some(1032);
        }
        434 => {
            return Some(435);
        }
        435 => {
            l.v431 = l.v163;
            let _ = memcpy(&[l.v163, (l.a1 as i64), (l.v21 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(984_i64)) == -1_i64) { 436 } else { 438 });
        }
        436 => {
            return Some(507);
        }
        437 => {
            return Some(438);
        }
        438 => {
            return Some(443);
        }
        439 => {
            l.v431 = 8_i64;
            l.v387 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(984_i64)) == -1_i64) { 440 } else { 442 });
        }
        _ => None,
    }
}

// split-helper 12/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=440..480
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part11(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    #[allow(non_snake_case)] let sub_18abd0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6efc40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f0e10 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        440 => {
            return Some(507);
        }
        441 => {
            return Some(442);
        }
        442 => {
            return Some(443);
        }
        443 => {
            return Some(444);
        }
        444 => {
            let _ = ((l.v365.wrapping_add(5_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v365.wrapping_add(3_i64)), 0_i64);
            let _ = ((l.v365.wrapping_add(0_i64)), 0_i64);
            let _ = ((l.v365.wrapping_add(1_i64)), 8_i64);
            let _ = ((l.v365.wrapping_add(2_i64)), 0_i64);
            let _ = sub_6f0e10(&[(l.v365.wrapping_add(3_i64)), ((l.v2 as i64).wrapping_add(1008_i64))]);
            l.v89 = (l.v365.wrapping_add(0_i64));
            l.v164 = ((l.v365.wrapping_add(2_i64)) as u64);
            l.v165 = (((l.v2 as i64).wrapping_add(1000_i64)) as u64);
            return Some(if ((l.v365.wrapping_add(0_i64)) < (l.v165 as i64)) { 445 } else { 476 });
        }
        445 => {
            l.v166 = (((l.v165 as i64).wrapping_sub((l.v365.wrapping_add(2_i64)))) as u64);
            l.v167 = 15793445268586944_i64;
            return Some(if (((l.v365.wrapping_add(6_i64)).wrapping_add((l.v365.wrapping_add(5_i64)))) < 0_i64) { 446 } else { 447 });
        }
        446 => {
            l.v167 = ((l.v365.wrapping_add(6_i64)).wrapping_add((l.v365.wrapping_add(5_i64))));
            return Some(447);
        }
        447 => {
            l.v4 = (((l.v365.wrapping_add(0_i64)).wrapping_sub((l.v365.wrapping_add(2_i64)))) as u64);
            return Some(if ((l.v167.wrapping_sub((l.v365.wrapping_add(2_i64)))) <= (l.v166 as i64)) { 448 } else { 450 });
        }
        448 => {
            return Some(462);
        }
        449 => {
            return Some(450);
        }
        450 => {
            return Some(if ((l.v167.wrapping_sub((l.v365.wrapping_add(2_i64)))) > (l.v4 as i64)) { 451 } else { 475 });
        }
        451 => {
            return Some(if (((l.v365.wrapping_add(6_i64)).wrapping_add((l.v365.wrapping_add(5_i64)))) >= (l.v365.wrapping_add(2_i64))) { 452 } else { 461 });
        }
        452 => {
            l.v324 = (l.v365.wrapping_add(0_i64));
            let _ = sub_18abd0(&[l.v561, (l.v365.wrapping_add(0_i64)), (l.v365.wrapping_add(1_i64)), l.v167, 8_i64, 584_i64]);
            return Some(if ((((l.v561.wrapping_add(0_i64)) as u32) as i64) != 1_i64) { 453 } else { 456 });
        }
        453 => {
            l.v315 = (l.v561.wrapping_add(1_i64));
            return Some(454);
        }
        454 => {
            let _ = ((l.v365.wrapping_add(1_i64)), l.v315);
            let _ = ((l.v365.wrapping_add(0_i64)), l.v167);
            l.v89 = l.v167;
            return Some(477);
        }
        455 => {
            return Some(456);
        }
        456 => {
            l.v89 = l.v324;
            return Some(if ((l.v166 as i64) <= (l.v4 as i64)) { 457 } else { 459 });
        }
        457 => {
            return Some(477);
        }
        458 => {
            return Some(459);
        }
        459 => {
            return Some(466);
        }
        460 => {
            return Some(461);
        }
        461 => {
            return Some(462);
        }
        462 => {
            return Some(if ((l.v166 as i64) <= (l.v4 as i64)) { 463 } else { 465 });
        }
        463 => {
            return Some(477);
        }
        464 => {
            return Some(465);
        }
        465 => {
            return Some(466);
        }
        466 => {
            return Some(if ((l.v165 as i64) >= (l.v164 as i64)) { 467 } else { 473 });
        }
        467 => {
            let _ = sub_18abd0(&[l.v561, l.v89, (l.v365.wrapping_add(1_i64)), (l.v165 as i64), 8_i64, 584_i64]);
            return Some(if ((((l.v561.wrapping_add(0_i64)) as u32) as i64) == 1_i64) { 468 } else { 471 });
        }
        468 => {
            return Some(469);
        }
        469 => {
            l.v316 = (sub_16c973(&[(l.v561.wrapping_add(1_i64)), (l.v561.wrapping_add(2_i64))]) as f64);
            l._ret = sub_6efc40(&[(l.v316 as i64)]);
            return None;
        }
        470 => {
            return Some(471);
        }
        471 => {
            l.v315 = (l.v561.wrapping_add(1_i64));
            l.v167 = (l.v165 as i64);
            return Some(454);
        }
        472 => {
            return Some(473);
        }
        473 => {
            return Some(403);
        }
        474 => {
            return Some(475);
        }
        475 => {
            return Some(476);
        }
        476 => {
            return Some(477);
        }
        477 => {
            l.v330 = (((l.v2 as i64).wrapping_add(992_i64)) as u64);
            l.v351 = (l.v165 as i64);
            l.v322 = l.v89;
            return Some(if ((l.v165 as i64) <= (l.v164 as i64)) { 478 } else { 492 });
        }
        478 => {
            let _ = ((l.v365.wrapping_add(2_i64)), (l.v165 as i64));
            l.v317 = (l.v365.wrapping_add(1_i64));
            return Some(if ((l.v165 as i64) != (l.v164 as i64)) { 479 } else { 488 });
        }
        479 => {
            l.v190 = ((584_i64.wrapping_mul((l.v165 as i64))).wrapping_add(((l.v365.wrapping_add(1_i64)).wrapping_add(432_i64))));
            l.v4 = (0_i64 as u64);
            return Some(480);
        }
        _ => None,
    }
}

// split-helper 13/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=480..520
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part12(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_18ae00 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f1040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        480 => {
            return Some(if ((l.v190.wrapping_add(120_i64)) != 0_i64) { 481 } else { 482 });
        }
        481 => {
            let _ = free(&[(l.v190.wrapping_add(128_i64))]);
            return Some(482);
        }
        482 => {
            return Some(if (l.v190 > 0_i64) { 483 } else { 484 });
        }
        483 => {
            let _ = free(&[(l.v190.wrapping_add(8_i64))]);
            return Some(484);
        }
        484 => {
            let _ = sub_5946b0(&[(l.v190.wrapping_add(48_i64))]);
            let _ = sub_5946b0(&[(l.v190.wrapping_add(80_i64))]);
            return Some(if ((l.v190.wrapping_add(24_i64)) > 0_i64) { 485 } else { 486 });
        }
        485 => {
            let _ = free(&[(l.v190.wrapping_add(32_i64))]);
            return Some(486);
        }
        486 => {
            l.v164 = (l.v164 as i64).wrapping_sub(1_i64) as u64;
            l.v190 = (l.v190 as i64).wrapping_add(584_i64);
            return Some(if ((l.v165 as i64) != (l.v164 as i64)) { 480 } else { 487 });
        }
        487 => {
            return Some(488);
        }
        488 => {
            let _ = ((l.v334 as i64), (l.v165 as i64));
            return Some(if ((l.v165 as i64) == 0_i64) { 489 } else { 491 });
        }
        489 => {
            return Some(494);
        }
        490 => {
            return Some(491);
        }
        491 => {
            return Some(513);
        }
        492 => {
            l.v317 = (l.v365.wrapping_add(1_i64));
            let _ = ((l.v334 as i64), (l.v164 as i64));
            return Some(if ((l.v164 as i64) == 0_i64) { 493 } else { 512 });
        }
        493 => {
            return Some(494);
        }
        494 => {
            l.v174 = l.v351;
            l.v175 = ((l.v334 as i64) as u64);
            l.v176 = l.v317;
            return Some(if ((l.v351.wrapping_sub((l.v334 as i64))) > (l.v322.wrapping_sub((l.v334 as i64)))) { 495 } else { 496 });
        }
        495 => {
            let _ = sub_18ae00(&[l.v365, (l.v334 as i64), (l.v351.wrapping_sub((l.v334 as i64))), 8_i64, 584_i64]);
            l.v176 = (l.v365.wrapping_add(1_i64));
            l.v175 = ((l.v365.wrapping_add(2_i64)) as u64);
            return Some(496);
        }
        496 => {
            l.v321 = (((l.v334 as i64).wrapping_sub(l.v174)) as u64);
            return Some(if ((l.v334 as i64) != l.v174) { 497 } else { 506 });
        }
        497 => {
            l.v177 = ((584_i64.wrapping_mul((l.v334 as i64))).wrapping_add((l.v330 as i64)));
            l.v331 = ((l.v175 as i64) as u64);
            l.v178 = (l.v176.wrapping_add((584_i64.wrapping_mul((l.v175 as i64)))));
            l.a1 = (0_i64 as u64);
            return Some(498);
        }
        498 => {
            let _ = ((l.v334 as i64), (l.v177.wrapping_add(72_i64)));
            l.v4 = ((l.v177.wrapping_add(71_i64)) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 499 } else { 503 });
        }
        499 => {
            l.v317 = l.v178;
            l.v180 = (l.v177.wrapping_add(70_i64));
            l.v181 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v181 == 0_i64) { 500 } else { 502 });
        }
        500 => {
            return Some(1033);
        }
        501 => {
            return Some(502);
        }
        502 => {
            l.v179 = l.v181;
            let _ = memcpy(&[l.v181, l.v180, (l.v4 as i64)]);
            return Some(504);
        }
        503 => {
            l.v179 = 1_i64;
            return Some(504);
        }
        504 => {
            l.v562 = ((l.v4 as i64) as u64);
            l.v563 = l.v179;
            l.v564 = ((l.v4 as i64) as u64);
            l.v4 = (l.v561 as u64);
            let _ = sub_6f1040(&[l.v561, l.v177]);
            l.v565 = (l.v334 as i64);
            let _ = memcpy(&[l.v178, l.v561, 584_i64]);
            l.a1 = (l.a1 as i64).wrapping_sub(1_i64) as u64;
            l.v178 = (l.v178 as i64).wrapping_add(584_i64);
            l.v177 = (l.v177 as i64).wrapping_add(73_i64);
            return Some(if ((l.v321 as i64) != (l.a1 as i64)) { 498 } else { 505 });
        }
        505 => {
            l.v175 = (((l.v331 as i64).wrapping_sub((l.a1 as i64))) as u64);
            return Some(506);
        }
        506 => {
            l.v2 = ((l.v336 as i64) as u64);
            let _ = ((l.v365.wrapping_add(2_i64)), (l.v175 as i64));
            l.v446 = (l.v365.wrapping_add(0_i64));
            let _ = qmemcpy(&[l.v561, (l.v365.wrapping_add(1_i64)), 48_i64]);
            l.v560 = (((l.v336 as i64).wrapping_add(1040_i64)) as i128);
            return Some(507);
        }
        507 => {
            let _ = ((l.v365.wrapping_add(4_i64)), (l.v408 as i64));
            let _ = (l.v365, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v456 = ((l.v358 as i64) as i128);
            return Some(if (((l.v2 as i64).wrapping_add(1272_i64)) == -1_i64) { 508 } else { 510 });
        }
        508 => {
            return Some(829);
        }
        509 => {
            return Some(510);
        }
        510 => {
            return Some(844);
        }
        511 => {
            return Some(512);
        }
        512 => {
            return Some(513);
        }
        513 => {
            l.v168 = (l.v317.wrapping_add(480_i64));
            l.v4 = ((l.v330 as i64) as u64);
            l.v169 = (l.v334 as i64);
            return Some(514);
        }
        514 => {
            return Some(if true { 515 } else { 530 });
        }
        515 => {
            let _ = ((l.v168.wrapping_add(12_i64)), ((l.v4 as i64).wrapping_add(576_i64)));
            l.v170 = ((l.v4 as i64).wrapping_add(560_i64));
            l.v171 = (((l.v4 as i64).wrapping_add(568_i64)) as u64);
            let _ = ((l.v168.wrapping_add(11_i64)), 0_i64);
            return Some(if ((l.v171 as i64) > (l.v168.wrapping_add(9_i64))) { 516 } else { 518 });
        }
        516 => {
            return Some(530);
        }
        517 => {
            return Some(518);
        }
        518 => {
            l.v172 = 0_i64;
            l.v173 = 0_i64;
            return Some(if ((l.v171 as i64) != 0_i64) { 519 } else { 521 });
        }
        519 => {
            return Some(531);
        }
        _ => None,
    }
}

// split-helper 14/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=520..560
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part13(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let free = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_5946b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f1040 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        520 => {
            return Some(521);
        }
        521 => {
            return Some(522);
        }
        522 => {
            let _ = ((l.v168.wrapping_add(11_i64)), ((l.v171 as i64).wrapping_add(l.v173)));
            let _ = sub_6f1040(&[l.v561, (l.v4 as i64)]);
            return Some(if ((l.v168.wrapping_sub(6_i64)) > 0_i64) { 523 } else { 524 });
        }
        523 => {
            let _ = free(&[(l.v168.wrapping_sub(5_i64))]);
            return Some(524);
        }
        524 => {
            let _ = sub_5946b0(&[l.v168]);
            let _ = sub_5946b0(&[(l.v168.wrapping_add(4_i64))]);
            return Some(if ((l.v168.wrapping_sub(3_i64)) > 0_i64) { 525 } else { 526 });
        }
        525 => {
            let _ = free(&[(l.v168.wrapping_sub(2_i64))]);
            return Some(526);
        }
        526 => {
            let _ = memcpy(&[(l.v168.wrapping_sub(60_i64)), l.v561, 552_i64]);
            l.v4 = ((l.v4 as i64).wrapping_add(584_i64) as u64);
            l.v168 = (l.v168 as i64).wrapping_add(73_i64);
            return Some(if (((l.v169.wrapping_neg()).wrapping_neg()) == 0_i64) { 527 } else { 529 });
        }
        527 => {
            return Some(494);
        }
        528 => {
            return Some(529);
        }
        529 => {
            return Some(514);
        }
        530 => {
            let _ = sub_16c9c0(&[(l.v168.wrapping_add(9_i64)), 0_i64, (l.v171 as i64)]);
            l.v172 = (l.v168.wrapping_add(11_i64));
            return Some(531);
        }
        531 => {
            let _ = memcpy(&[(l.v172.wrapping_add((l.v168.wrapping_add(10_i64)))), l.v170, (l.v171 as i64)]);
            l.v173 = l.v172;
            return Some(522);
        }
        532 => {
            return Some(533);
        }
        533 => {
            return Some(534);
        }
        534 => {
            l.v387 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(984_i64)) == -1_i64) { 535 } else { 537 });
        }
        535 => {
            return Some(507);
        }
        536 => {
            return Some(537);
        }
        537 => {
            return Some(444);
        }
        538 => {
            return Some(539);
        }
        539 => {
            return Some(544);
        }
        540 => {
            l.v321 = ((l.v561.wrapping_add(1_i64)) as u64);
            let _ = ((l.v334 as i64), (l.v125 as i64));
            return Some(if ((l.v125 as i64) == 0_i64) { 541 } else { 543 });
        }
        541 => {
            return Some(417);
        }
        542 => {
            return Some(543);
        }
        543 => {
            return Some(544);
        }
        544 => {
            l.v4 = ((l.v328.wrapping_add(88_i64)) as u64);
            l.v130 = ((l.v321 as i64).wrapping_add(64_i64));
            l.v131 = (l.v334 as i64);
            return Some(545);
        }
        545 => {
            return Some(if true { 546 } else { 557 });
        }
        546 => {
            let _ = ((l.v130.wrapping_add(3_i64)), (l.v4 as i64));
            l.v134 = ((l.v4 as i64).wrapping_sub(16_i64));
            l.v144 = (((l.v4 as i64).wrapping_sub(8_i64)) as u64);
            let _ = ((l.v130.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v144 as i64) > l.v130) { 547 } else { 548 });
        }
        547 => {
            l.v133 = l.v134;
            let _ = sub_16c9c0(&[l.v130, 0_i64, (l.v144 as i64)]);
            l.v134 = l.v133;
            l.v135 = ((l.v130.wrapping_add(2_i64)) as u64);
            return Some(552);
        }
        548 => {
            l.v135 = (0_i64 as u64);
            l.v136 = (0_i64 as u64);
            return Some(if ((l.v144 as i64) == 0_i64) { 549 } else { 551 });
        }
        549 => {
            return Some(553);
        }
        550 => {
            return Some(551);
        }
        551 => {
            return Some(552);
        }
        552 => {
            let _ = memcpy(&[((l.v135 as i64).wrapping_add((l.v130.wrapping_add(1_i64)))), l.v134, (l.v144 as i64)]);
            l.v136 = ((l.v135 as i64) as u64);
            return Some(553);
        }
        553 => {
            let _ = ((l.v130.wrapping_add(2_i64)), ((l.v144 as i64).wrapping_add((l.v136 as i64))));
            l.v137 = (((l.v4 as i64).wrapping_sub(80_i64)) as u64);
            l.v138 = (((l.v4 as i64).wrapping_sub(72_i64)) as u64);
            l.v139 = (((l.v4 as i64).wrapping_sub(64_i64)) as u64);
            l.v140 = (((l.v4 as i64).wrapping_sub(56_i64)) as u64);
            l.v141 = (((l.v4 as i64).wrapping_sub(48_i64)) as u64);
            l.v142 = (((l.v4 as i64).wrapping_sub(40_i64)) as u64);
            l.v143 = (((l.v4 as i64).wrapping_sub(32_i64)) as u64);
            let _ = ((l.v130.wrapping_sub(8_i64)), ((l.v4 as i64).wrapping_sub(88_i64)));
            let _ = ((l.v130.wrapping_sub(7_i64)), (l.v137 as i64));
            let _ = ((l.v130.wrapping_sub(6_i64)), (l.v138 as i64));
            let _ = ((l.v130.wrapping_sub(5_i64)), (l.v139 as i64));
            let _ = ((l.v130.wrapping_sub(4_i64)), (l.v140 as i64));
            let _ = ((l.v130.wrapping_sub(3_i64)), (l.v141 as i64));
            let _ = ((l.v130.wrapping_sub(2_i64)), (l.v142 as i64));
            let _ = ((l.v130.wrapping_sub(1_i64)), (l.v143 as i64));
            l.v4 = ((l.v4 as i64).wrapping_add(96_i64) as u64);
            l.v130 = (l.v130 as i64).wrapping_add(12_i64);
            return Some(if (((l.v131.wrapping_neg()).wrapping_neg()) == 0_i64) { 554 } else { 556 });
        }
        554 => {
            return Some(417);
        }
        555 => {
            return Some(556);
        }
        556 => {
            return Some(545);
        }
        557 => {
            return Some(558);
        }
        558 => {
            return Some(559);
        }
        559 => {
            l.v446 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(960_i64)) != -1_i64) { 560 } else { 562 });
        }
        _ => None,
    }
}

// split-helper 15/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=560..600
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part14(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c9c0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        560 => {
            return Some(431);
        }
        561 => {
            return Some(562);
        }
        562 => {
            return Some(534);
        }
        563 => {
            return Some(564);
        }
        564 => {
            return Some(569);
        }
        565 => {
            l.v321 = ((l.v561.wrapping_add(1_i64)) as u64);
            let _ = ((l.v334 as i64), (l.v91 as i64));
            return Some(if ((l.v91 as i64) == 0_i64) { 566 } else { 568 });
        }
        566 => {
            return Some(362);
        }
        567 => {
            return Some(568);
        }
        568 => {
            return Some(569);
        }
        569 => {
            l.v4 = ((l.v326.wrapping_add(72_i64)) as u64);
            l.v96 = ((l.v321 as i64).wrapping_add(48_i64));
            l.v97 = (l.v334 as i64);
            return Some(570);
        }
        570 => {
            return Some(if true { 571 } else { 582 });
        }
        571 => {
            let _ = ((l.v96.wrapping_add(3_i64)), (l.v4 as i64));
            l.v100 = ((l.v4 as i64).wrapping_sub(16_i64));
            l.v108 = (((l.v4 as i64).wrapping_sub(8_i64)) as u64);
            let _ = ((l.v96.wrapping_add(2_i64)), 0_i64);
            return Some(if ((l.v108 as i64) > l.v96) { 572 } else { 573 });
        }
        572 => {
            l.v99 = l.v100;
            let _ = sub_16c9c0(&[l.v96, 0_i64, (l.v108 as i64)]);
            l.v100 = l.v99;
            l.v101 = ((l.v96.wrapping_add(2_i64)) as u64);
            return Some(577);
        }
        573 => {
            l.v101 = (0_i64 as u64);
            l.v102 = (0_i64 as u64);
            return Some(if ((l.v108 as i64) == 0_i64) { 574 } else { 576 });
        }
        574 => {
            return Some(578);
        }
        575 => {
            return Some(576);
        }
        576 => {
            return Some(577);
        }
        577 => {
            let _ = memcpy(&[((l.v101 as i64).wrapping_add((l.v96.wrapping_add(1_i64)))), l.v100, (l.v108 as i64)]);
            l.v102 = ((l.v101 as i64) as u64);
            return Some(578);
        }
        578 => {
            let _ = ((l.v96.wrapping_add(2_i64)), ((l.v108 as i64).wrapping_add((l.v102 as i64))));
            l.v103 = (((l.v4 as i64).wrapping_sub(64_i64)) as u64);
            l.v104 = (((l.v4 as i64).wrapping_sub(56_i64)) as u64);
            l.v105 = (((l.v4 as i64).wrapping_sub(48_i64)) as u64);
            l.v106 = (((l.v4 as i64).wrapping_sub(40_i64)) as u64);
            l.v107 = (((l.v4 as i64).wrapping_sub(32_i64)) as u64);
            let _ = ((l.v96.wrapping_sub(6_i64)), ((l.v4 as i64).wrapping_sub(72_i64)));
            let _ = ((l.v96.wrapping_sub(5_i64)), (l.v103 as i64));
            let _ = ((l.v96.wrapping_sub(4_i64)), (l.v104 as i64));
            let _ = ((l.v96.wrapping_sub(3_i64)), (l.v105 as i64));
            let _ = ((l.v96.wrapping_sub(2_i64)), (l.v106 as i64));
            let _ = ((l.v96.wrapping_sub(1_i64)), (l.v107 as i64));
            l.v4 = ((l.v4 as i64).wrapping_add(80_i64) as u64);
            l.v96 = (l.v96 as i64).wrapping_add(10_i64);
            return Some(if (((l.v97.wrapping_neg()).wrapping_neg()) == 0_i64) { 579 } else { 581 });
        }
        579 => {
            return Some(362);
        }
        580 => {
            return Some(581);
        }
        581 => {
            return Some(570);
        }
        582 => {
            return Some(583);
        }
        583 => {
            return Some(584);
        }
        584 => {
            l.v435 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(888_i64)) != -1_i64) { 585 } else { 587 });
        }
        585 => {
            return Some(376);
        }
        586 => {
            return Some(587);
        }
        587 => {
            return Some(559);
        }
        588 => {
            return Some(589);
        }
        589 => {
            return Some(590);
        }
        590 => {
            let _ = ((l.v334 as i64), ((l.v2 as i64).wrapping_add(1088_i64)));
            l.v352 = (376_i64.wrapping_mul(l.v40));
            l.v416 = malloc(&[(376_i64.wrapping_mul(l.v40))]);
            return Some(if (l.v416 == 0_i64) { 591 } else { 593 });
        }
        591 => {
            return Some(1037);
        }
        592 => {
            return Some(593);
        }
        593 => {
            l.v317 = ((l.v334 as i64).wrapping_add(360_i64));
            l.v4 = (0_i64 as u64);
            return Some(594);
        }
        594 => {
            return Some(if (l.v352 != (l.v4 as i64)) { 595 } else { 822 });
        }
        595 => {
            l.v45 = -1_i64;
            l.v46 = -1_i64;
            return Some(if (((l.v334 as i64).wrapping_add(64_i64)) != -1_i64) { 596 } else { 606 });
        }
        596 => {
            l.v46 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(280_i64))));
            return Some(if (l.v46 == 0_i64) { 597 } else { 602 });
        }
        597 => {
            l.v356 = 8_i64;
            l.v8 = ((if (((l.v334 as i64).wrapping_add(88_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v371 = 0_i64;
            return Some(if ((l.v8 as i64) != 0_i64) { 598 } else { 600 });
        }
        598 => {
            return Some(616);
        }
        599 => {
            return Some(600);
        }
        _ => None,
    }
}

// split-helper 16/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=600..640
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part15(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        600 => {
            return Some(608);
        }
        601 => {
            return Some(602);
        }
        602 => {
            l.a1 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(288_i64)))) as u64);
            l.v21 = ((8_i64.wrapping_mul(l.v46)) as u64);
            l.v47 = malloc(&[(8_i64.wrapping_mul(l.v46))]);
            return Some(if (l.v47 == 0_i64) { 603 } else { 605 });
        }
        603 => {
            return Some(1032);
        }
        604 => {
            return Some(605);
        }
        605 => {
            l.v356 = l.v47;
            let _ = memcpy(&[l.v47, (l.a1 as i64), (8_i64.wrapping_mul(l.v46))]);
            l.v45 = -1_i64;
            return Some(606);
        }
        606 => {
            l.v8 = ((if (((l.v334 as i64).wrapping_add(88_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v371 = l.v46;
            return Some(if (!((l.v8 as i64) != 0_i64)) { 607 } else { 615 });
        }
        607 => {
            return Some(608);
        }
        608 => {
            l.v48 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(256_i64))));
            return Some(if (l.v48 != 0_i64) { 609 } else { 613 });
        }
        609 => {
            l.a1 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(264_i64)))) as u64);
            l.v49 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(256_i64))));
            l.v21 = ((8_i64.wrapping_mul(l.v48)) as u64);
            l.v50 = malloc(&[(8_i64.wrapping_mul(l.v48))]);
            return Some(if (l.v50 == 0_i64) { 610 } else { 612 });
        }
        610 => {
            return Some(1032);
        }
        611 => {
            return Some(612);
        }
        612 => {
            l.v355 = l.v50;
            let _ = memcpy(&[l.v50, (l.a1 as i64), (l.v21 as i64)]);
            l.v45 = l.v49;
            return Some(614);
        }
        613 => {
            l.v355 = 8_i64;
            l.v45 = 0_i64;
            return Some(614);
        }
        614 => {
            return Some(615);
        }
        615 => {
            return Some(616);
        }
        616 => {
            l.v370 = l.v45;
            l.v363 = (l.v334 as i64);
            l.v362 = ((l.v334 as i64).wrapping_add(8_i64));
            l.v385 = (((l.v334 as i64).wrapping_add(16_i64)) as u64);
            l.v361 = ((l.v334 as i64).wrapping_add(24_i64));
            l.v325 = (((l.v334 as i64).wrapping_add(160_i64)) as i8);
            l.v364 = l.v40;
            l.v51 = ((l.v321 as i64) as u64);
            return Some(match (l.v325 as i64) {
                1_i64 => 618, /* unrecovered variant at 0x6e9820 */
                2_i64 => 620, /* unrecovered variant at 0x6e9820 */
                3_i64 => 622, /* unrecovered variant at 0x6e9820 */
                4_i64 => 630, /* unrecovered variant at 0x6e9820 */
                5_i64 => 632, /* unrecovered variant at 0x6e9820 */
                _ => 640, /* unrecovered default arm at 0x6e9820 */
            });
        }
        617 => {
            return Some(618);
        }
        618 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(199_i64)))));
            return Some(642);
        }
        619 => {
            return Some(620);
        }
        620 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(192_i64)))));
            return Some(642);
        }
        621 => {
            return Some(622);
        }
        622 => {
            l.v21 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(176_i64)))) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 623 } else { 627 });
        }
        623 => {
            l.v52 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(184_i64))));
            l.v53 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(176_i64))))]);
            return Some(if (l.v53 == 0_i64) { 624 } else { 626 });
        }
        624 => {
            return Some(1031);
        }
        625 => {
            return Some(626);
        }
        626 => {
            l.a1 = (l.v53 as u64);
            let _ = memcpy(&[l.v53, l.v52, (l.v21 as i64)]);
            l.v51 = ((l.v321 as i64) as u64);
            return Some(628);
        }
        627 => {
            l.a1 = (1_i64 as u64);
            return Some(628);
        }
        628 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(642);
        }
        629 => {
            return Some(630);
        }
        630 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(184_i64)))), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(176_i64))))]);
            return Some(642);
        }
        631 => {
            return Some(632);
        }
        632 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(176_i64)))) != 0_i64) { 633 } else { 637 });
        }
        633 => {
            l.v54 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(192_i64))));
            return Some(if (l.v54 == 0_i64) { 634 } else { 636 });
        }
        634 => {
            return Some(1303);
        }
        635 => {
            return Some(636);
        }
        636 => {
            let _ = sub_613350(&[0_i64, l.v54, (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(184_i64))))]);
            return Some(638);
        }
        637 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(638);
        }
        638 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(642);
        }
        639 => {
            return Some(640);
        }
        _ => None,
    }
}

// split-helper 17/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=640..680
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part16(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        640 => {
            return Some(642);
        }
        641 => {
            return Some(642);
        }
        642 => {
            l.v368 = ((l.v334 as i64).wrapping_add(32_i64));
            l.v367 = ((l.v334 as i64).wrapping_add(40_i64));
            l.v55 = ((l.v334 as i64).wrapping_add(192_i64));
            l.v369 = (((((l.v369 as i64) >> 32) << 32) | ((((l.v334 as i64).wrapping_add(192_i64)) as u32) as i64)));
            return Some(match l.v55 {
                1_i64 => 644, /* unrecovered variant at 0x6e9820 */
                2_i64 => 646, /* unrecovered variant at 0x6e9820 */
                3_i64 => 648, /* unrecovered variant at 0x6e9820 */
                4_i64 => 656, /* unrecovered variant at 0x6e9820 */
                5_i64 => 658, /* unrecovered variant at 0x6e9820 */
                _ => 666, /* unrecovered default arm at 0x6e9820 */
            });
        }
        643 => {
            return Some(644);
        }
        644 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(167_i64)))));
            return Some(668);
        }
        645 => {
            return Some(646);
        }
        646 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(160_i64)))));
            return Some(668);
        }
        647 => {
            return Some(648);
        }
        648 => {
            l.v21 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(144_i64)))) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 649 } else { 653 });
        }
        649 => {
            l.v56 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(152_i64))));
            l.v57 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(144_i64))))]);
            return Some(if (l.v57 == 0_i64) { 650 } else { 652 });
        }
        650 => {
            return Some(1031);
        }
        651 => {
            return Some(652);
        }
        652 => {
            l.a1 = (l.v57 as u64);
            let _ = memcpy(&[l.v57, l.v56, (l.v21 as i64)]);
            l.v51 = ((l.v321 as i64) as u64);
            return Some(654);
        }
        653 => {
            l.a1 = (1_i64 as u64);
            return Some(654);
        }
        654 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(668);
        }
        655 => {
            return Some(656);
        }
        656 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(152_i64)))), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(144_i64))))]);
            return Some(668);
        }
        657 => {
            return Some(658);
        }
        658 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(144_i64)))) != 0_i64) { 659 } else { 663 });
        }
        659 => {
            l.v58 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(160_i64))));
            return Some(if (l.v58 == 0_i64) { 660 } else { 662 });
        }
        660 => {
            return Some(1303);
        }
        661 => {
            return Some(662);
        }
        662 => {
            let _ = sub_613350(&[0_i64, l.v58, (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(152_i64))))]);
            return Some(664);
        }
        663 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(664);
        }
        664 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(668);
        }
        665 => {
            return Some(666);
        }
        666 => {
            return Some(668);
        }
        667 => {
            return Some(668);
        }
        668 => {
            l.v59 = ((l.v334 as i64).wrapping_add(224_i64));
            l.v366 = (((((l.v366 as i64) >> 32) << 32) | ((((l.v334 as i64).wrapping_add(224_i64)) as u32) as i64)));
            return Some(match l.v59 {
                1_i64 => 670, /* unrecovered variant at 0x6e9820 */
                2_i64 => 672, /* unrecovered variant at 0x6e9820 */
                3_i64 => 674, /* unrecovered variant at 0x6e9820 */
                4_i64 => 682, /* unrecovered variant at 0x6e9820 */
                5_i64 => 684, /* unrecovered variant at 0x6e9820 */
                _ => 692, /* unrecovered default arm at 0x6e9820 */
            });
        }
        669 => {
            return Some(670);
        }
        670 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(135_i64)))));
            return Some(694);
        }
        671 => {
            return Some(672);
        }
        672 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(128_i64)))));
            return Some(694);
        }
        673 => {
            return Some(674);
        }
        674 => {
            l.v21 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(112_i64)))) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 675 } else { 679 });
        }
        675 => {
            l.v60 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(120_i64))));
            l.v61 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(112_i64))))]);
            return Some(if (l.v61 == 0_i64) { 676 } else { 678 });
        }
        676 => {
            return Some(1031);
        }
        677 => {
            return Some(678);
        }
        678 => {
            l.a1 = (l.v61 as u64);
            let _ = memcpy(&[l.v61, l.v60, (l.v21 as i64)]);
            l.v51 = ((l.v321 as i64) as u64);
            return Some(680);
        }
        679 => {
            l.a1 = (1_i64 as u64);
            return Some(680);
        }
        _ => None,
    }
}

// split-helper 18/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=680..720
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part17(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        680 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(694);
        }
        681 => {
            return Some(682);
        }
        682 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(120_i64)))), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(112_i64))))]);
            return Some(694);
        }
        683 => {
            return Some(684);
        }
        684 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(112_i64)))) != 0_i64) { 685 } else { 689 });
        }
        685 => {
            l.v62 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(128_i64))));
            return Some(if (l.v62 == 0_i64) { 686 } else { 688 });
        }
        686 => {
            return Some(1303);
        }
        687 => {
            return Some(688);
        }
        688 => {
            let _ = sub_613350(&[0_i64, l.v62, (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(120_i64))))]);
            return Some(690);
        }
        689 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(690);
        }
        690 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(694);
        }
        691 => {
            return Some(692);
        }
        692 => {
            return Some(694);
        }
        693 => {
            return Some(694);
        }
        694 => {
            l.v63 = (((l.v334 as i64).wrapping_add(256_i64)) as i32);
            l.v360 = (((((l.v360 as i64) >> 32) << 32) | (((l.v63 as i64) as u32) as i64)));
            return Some(match (l.v63 as i64) {
                1_i64 => 696, /* unrecovered variant at 0x6e9820 */
                2_i64 => 698, /* unrecovered variant at 0x6e9820 */
                3_i64 => 700, /* unrecovered variant at 0x6e9820 */
                4_i64 => 708, /* unrecovered variant at 0x6e9820 */
                5_i64 => 710, /* unrecovered variant at 0x6e9820 */
                _ => 819, /* unrecovered default arm at 0x6e9820 */
            });
        }
        695 => {
            return Some(696);
        }
        696 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(103_i64)))));
            return Some(717);
        }
        697 => {
            return Some(698);
        }
        698 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(96_i64)))));
            return Some(717);
        }
        699 => {
            return Some(700);
        }
        700 => {
            l.v21 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(80_i64)))) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 701 } else { 705 });
        }
        701 => {
            l.v64 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(88_i64))));
            l.v65 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(80_i64))))]);
            return Some(if (l.v65 == 0_i64) { 702 } else { 704 });
        }
        702 => {
            return Some(1031);
        }
        703 => {
            return Some(704);
        }
        704 => {
            l.v66 = l.v65;
            let _ = memcpy(&[l.v65, l.v64, (l.v21 as i64)]);
            l.v51 = ((l.v321 as i64) as u64);
            return Some(706);
        }
        705 => {
            l.v66 = 1_i64;
            return Some(706);
        }
        706 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v66);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(717);
        }
        707 => {
            return Some(708);
        }
        708 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(88_i64)))), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(80_i64))))]);
            return Some(717);
        }
        709 => {
            return Some(710);
        }
        710 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(80_i64)))) != 0_i64) { 711 } else { 715 });
        }
        711 => {
            l.v67 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(96_i64))));
            return Some(if (l.v67 == 0_i64) { 712 } else { 714 });
        }
        712 => {
            return Some(1303);
        }
        713 => {
            return Some(714);
        }
        714 => {
            let _ = sub_613350(&[0_i64, l.v67, (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(88_i64))))]);
            return Some(716);
        }
        715 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(716);
        }
        716 => {
            let _ = qmemcpy(&[(0_i64.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(717);
        }
        717 => {
            l.v351 = -1_i64;
            l.v21 = (-1_i64 as u64);
            return Some(if (((l.v334 as i64).wrapping_add(112_i64)) == -1_i64) { 718 } else { 720 });
        }
        718 => {
            return Some(737);
        }
        719 => {
            return Some(720);
        }
        _ => None,
    }
}

// split-helper 19/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=720..760
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part18(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        720 => {
            l.v21 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(232_i64)))) as u64);
            return Some(if ((l.v21 as i64) == 0_i64) { 721 } else { 733 });
        }
        721 => {
            l.v354 = 8_i64;
            l.v21 = (0_i64 as u64);
            return Some(if (((l.v334 as i64).wrapping_add(136_i64)) == -1_i64) { 722 } else { 724 });
        }
        722 => {
            return Some(741);
        }
        723 => {
            return Some(724);
        }
        724 => {
            return Some(725);
        }
        725 => {
            l.v51 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(208_i64)))) as u64);
            return Some(if ((l.v51 as i64) != 0_i64) { 726 } else { 730 });
        }
        726 => {
            l.a1 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(216_i64)))) as u64);
            l.v70 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(208_i64))))]);
            return Some(if (l.v70 == 0_i64) { 727 } else { 729 });
        }
        727 => {
            return Some(1030);
        }
        728 => {
            return Some(729);
        }
        729 => {
            l.v353 = l.v70;
            let _ = memcpy(&[l.v70, (l.a1 as i64), (l.v51 as i64)]);
            l.v351 = (l.v51 as i64);
            return Some(731);
        }
        730 => {
            l.v353 = 1_i64;
            l.v51 = (0_i64 as u64);
            l.v351 = 0_i64;
            return Some(731);
        }
        731 => {
            return Some(741);
        }
        732 => {
            return Some(733);
        }
        733 => {
            l.v68 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(240_i64))));
            l.a1 = ((8_i64.wrapping_mul((l.v21 as i64))) as u64);
            l.v69 = malloc(&[(8_i64.wrapping_mul((l.v21 as i64)))]);
            return Some(if (l.v69 == 0_i64) { 734 } else { 736 });
        }
        734 => {
            return Some(1034);
        }
        735 => {
            return Some(736);
        }
        736 => {
            l.v354 = l.v69;
            let _ = memcpy(&[l.v69, l.v68, (8_i64.wrapping_mul((l.v21 as i64)))]);
            l.v51 = ((l.v321 as i64) as u64);
            return Some(737);
        }
        737 => {
            return Some(if (((l.v334 as i64).wrapping_add(136_i64)) != -1_i64) { 738 } else { 740 });
        }
        738 => {
            return Some(725);
        }
        739 => {
            return Some(740);
        }
        740 => {
            return Some(741);
        }
        741 => {
            l.a1 = (((l.v334 as i64).wrapping_add(288_i64)) as u64);
            l.v321 = ((l.v51 as i64) as u64);
            return Some(match ((l.v334 as i64).wrapping_add(288_i64)) {
                1_i64 => 743, /* unrecovered variant at 0x6e9820 */
                2_i64 => 745, /* unrecovered variant at 0x6e9820 */
                3_i64 => 747, /* unrecovered variant at 0x6e9820 */
                4_i64 => 755, /* unrecovered variant at 0x6e9820 */
                5_i64 => 757, /* unrecovered variant at 0x6e9820 */
                _ => 765, /* unrecovered default arm at 0x6e9820 */
            });
        }
        742 => {
            return Some(743);
        }
        743 => {
            let _ = ((((((l.v365.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(71_i64)))));
            return Some(767);
        }
        744 => {
            return Some(745);
        }
        745 => {
            let _ = ((l.v365.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(64_i64)))));
            return Some(767);
        }
        746 => {
            return Some(747);
        }
        747 => {
            l.v71 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(48_i64)))) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 748 } else { 752 });
        }
        748 => {
            l.v72 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(56_i64))));
            l.v73 = malloc(&[(l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(48_i64))))]);
            return Some(if (l.v73 == 0_i64) { 749 } else { 751 });
        }
        749 => {
            return Some(1029);
        }
        750 => {
            return Some(751);
        }
        751 => {
            l.v74 = l.v73;
            let _ = memcpy(&[l.v73, l.v72, (l.v71 as i64)]);
            return Some(753);
        }
        752 => {
            l.v74 = 1_i64;
            return Some(753);
        }
        753 => {
            let _ = ((l.v365.wrapping_add(1_i64)), (l.v71 as i64));
            let _ = ((l.v365.wrapping_add(2_i64)), l.v74);
            let _ = ((l.v365.wrapping_add(3_i64)), (l.v71 as i64));
            return Some(767);
        }
        754 => {
            return Some(755);
        }
        755 => {
            let _ = sub_613150(&[(l.v365.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(56_i64)))), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(48_i64))))]);
            return Some(767);
        }
        756 => {
            return Some(757);
        }
        757 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(48_i64)))) != 0_i64) { 758 } else { 762 });
        }
        758 => {
            l.v75 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(64_i64))));
            return Some(if (l.v75 == 0_i64) { 759 } else { 761 });
        }
        759 => {
            return Some(1303);
        }
        _ => None,
    }
}

// split-helper 20/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=760..800
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part19(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        760 => {
            return Some(761);
        }
        761 => {
            let _ = sub_613350(&[0_i64, l.v75, (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(56_i64))))]);
            return Some(763);
        }
        762 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(763);
        }
        763 => {
            let _ = qmemcpy(&[(l.v365.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(767);
        }
        764 => {
            return Some(765);
        }
        765 => {
            return Some(767);
        }
        766 => {
            return Some(767);
        }
        767 => {
            l.v76 = ((l.v334 as i64).wrapping_add(48_i64));
            l.v77 = ((l.v334 as i64).wrapping_add(56_i64));
            l.v51 = (((l.v334 as i64).wrapping_add(320_i64)) as u64);
            return Some(match ((l.v334 as i64).wrapping_add(320_i64)) {
                1_i64 => 769, /* unrecovered variant at 0x6e9820 */
                2_i64 => 774, /* unrecovered variant at 0x6e9820 */
                3_i64 => 779, /* unrecovered variant at 0x6e9820 */
                4_i64 => 791, /* unrecovered variant at 0x6e9820 */
                5_i64 => 796, /* unrecovered variant at 0x6e9820 */
                _ => 815, /* unrecovered default arm at 0x6e9820 */
            });
        }
        768 => {
            return Some(769);
        }
        769 => {
            let _ = ((((((l.v561.wrapping_add(0_i64)) as u64) >> 8) as u8) as i64), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(39_i64)))));
            return Some(if (((l.v334 as i64).wrapping_add(368_i64)) == 0_i64) { 770 } else { 772 });
        }
        770 => {
            return Some(809);
        }
        771 => {
            return Some(772);
        }
        772 => {
            return Some(804);
        }
        773 => {
            return Some(774);
        }
        774 => {
            let _ = ((l.v561.wrapping_add(1_i64)), (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(32_i64)))));
            return Some(if (((l.v334 as i64).wrapping_add(368_i64)) == 0_i64) { 775 } else { 777 });
        }
        775 => {
            return Some(809);
        }
        776 => {
            return Some(777);
        }
        777 => {
            return Some(804);
        }
        778 => {
            return Some(779);
        }
        779 => {
            l.v71 = ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(16_i64)))) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 780 } else { 784 });
        }
        780 => {
            l.v343 = ((l.v334 as i64).wrapping_add(56_i64));
            l.v350 = ((l.v334 as i64).wrapping_add(48_i64));
            l.src = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(24_i64))));
            l.v80 = malloc(&[(l.v71 as i64)]);
            return Some(if (l.v80 == 0_i64) { 781 } else { 783 });
        }
        781 => {
            return Some(1029);
        }
        782 => {
            return Some(783);
        }
        783 => {
            l.v81 = l.v80;
            let _ = memcpy(&[l.v80, l.src, (l.v71 as i64)]);
            l.v76 = l.v350;
            l.v77 = l.v343;
            return Some(785);
        }
        784 => {
            l.v81 = 1_i64;
            return Some(785);
        }
        785 => {
            let _ = ((l.v561.wrapping_add(1_i64)), (l.v71 as i64));
            let _ = ((l.v561.wrapping_add(2_i64)), l.v81);
            let _ = ((l.v561.wrapping_add(3_i64)), (l.v71 as i64));
            return Some(786);
        }
        786 => {
            return Some(if (((l.v334 as i64).wrapping_add(368_i64)) != 0_i64) { 787 } else { 789 });
        }
        787 => {
            return Some(804);
        }
        788 => {
            return Some(789);
        }
        789 => {
            return Some(809);
        }
        790 => {
            return Some(791);
        }
        791 => {
            l.v78 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(24_i64))));
            l.v79 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(16_i64))));
            l.v350 = ((l.v334 as i64).wrapping_add(48_i64));
            l.v342 = l.v77;
            let _ = sub_613150(&[(l.v561.wrapping_add(1_i64)), l.v78, l.v79]);
            l.v77 = l.v342;
            l.v76 = l.v350;
            return Some(if (((l.v334 as i64).wrapping_add(368_i64)) == 0_i64) { 792 } else { 794 });
        }
        792 => {
            return Some(809);
        }
        793 => {
            return Some(794);
        }
        794 => {
            return Some(804);
        }
        795 => {
            return Some(796);
        }
        796 => {
            return Some(if ((l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(16_i64)))) != 0_i64) { 797 } else { 801 });
        }
        797 => {
            l.v82 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(32_i64))));
            return Some(if (l.v82 == 0_i64) { 798 } else { 800 });
        }
        798 => {
            return Some(1303);
        }
        799 => {
            return Some(800);
        }
        _ => None,
    }
}

// split-helper 21/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=800..840
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part20(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let qmemcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        800 => {
            l.v83 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(24_i64))));
            l.v350 = ((l.v334 as i64).wrapping_add(48_i64));
            l.v344 = l.v77;
            let _ = sub_613350(&[0_i64, l.v82, l.v83]);
            l.v77 = l.v344;
            l.v76 = l.v350;
            return Some(802);
        }
        801 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(802);
        }
        802 => {
            let _ = qmemcpy(&[(l.v561.wrapping_add(1_i64)), 0_i64, 24_i64]);
            return Some(if (((l.v334 as i64).wrapping_add(368_i64)) != 0_i64) { 803 } else { 808 });
        }
        803 => {
            return Some(804);
        }
        804 => {
            l.v84 = (l.v317.wrapping_add(((l.v4 as i64).wrapping_sub(8_i64))));
            return Some(if (l.v84 == 0_i64) { 805 } else { 807 });
        }
        805 => {
            return Some(1303);
        }
        806 => {
            return Some(807);
        }
        807 => {
            l.v85 = ((l.a1 as i64) as u32);
            l.v86 = l.v76;
            l.v345 = l.v77;
            let _ = sub_613350(&[0_i64, l.v84, (l.v317.wrapping_add((l.v4 as i64)))]);
            l.v77 = l.v345;
            l.v76 = l.v86;
            l.a1 = ((l.v85 as i64) as u64);
            return Some(810);
        }
        808 => {
            return Some(809);
        }
        809 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(810);
        }
        810 => {
            l.v41 = l.v364;
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            l.v42 = l.v416;
            let _ = ((l.v416.wrapping_add((l.v4 as i64))), l.v363);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(8_i64)))), l.v362);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(16_i64)))), (l.v385 as i64));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(24_i64)))), l.v361);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(32_i64)))), l.v368);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(40_i64)))), l.v367);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(48_i64)))), l.v76);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(56_i64)))), l.v77);
            l.v43 = l.v371;
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(64_i64)))), l.v371);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(72_i64)))), l.v356);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(80_i64)))), l.v43);
            l.v44 = l.v370;
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(88_i64)))), l.v370);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(96_i64)))), l.v355);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(104_i64)))), l.v44);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(112_i64)))), (l.v21 as i64));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(120_i64)))), l.v354);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(128_i64)))), (l.v21 as i64));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(136_i64)))), l.v351);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(144_i64)))), l.v353);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(152_i64)))), (l.v321 as i64));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(160_i64)))), (l.v325 as i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(176_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(161_i64)))), 0_i64);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(192_i64)))), l.v369);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(193_i64)))), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(208_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(224_i64)))), l.v366);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(225_i64)))), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(240_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(256_i64)))), l.v360);
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(257_i64)))), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(272_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(288_i64)))), (l.a1 as i64));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v365.wrapping_add(2_i64)));
            let _ = (0_i64, (l.v365.wrapping_add(1_i64)));
            let _ = (((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)), (l.v561.wrapping_add(2_i64)));
            let _ = (0_i64, (l.v561.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(289_i64)))), (l.v365.wrapping_add(1_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(304_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(320_i64)))), (l.v51 as i64));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(336_i64)))), ((0_i64.wrapping_add(1_i64)).wrapping_add(7_i64)));
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(321_i64)))), 0_i64);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(368_i64)))), (0_i64.wrapping_add(2_i64)));
            l.v40 = (l.v41.wrapping_sub(1_i64));
            let _ = ((l.v334 as i64), ((l.v334 as i64).wrapping_add(376_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v42.wrapping_add(((l.v4 as i64).wrapping_add(352_i64)))), 0_i64);
            l.v4 = ((l.v4 as i64).wrapping_add(376_i64) as u64);
            return Some(if (l.v40 == 0_i64) { 811 } else { 813 });
        }
        811 => {
            return Some(823);
        }
        812 => {
            return Some(813);
        }
        813 => {
            return Some(817);
        }
        814 => {
            return Some(815);
        }
        815 => {
            return Some(786);
        }
        816 => {
            return Some(817);
        }
        817 => {
            return Some(821);
        }
        818 => {
            return Some(819);
        }
        819 => {
            return Some(717);
        }
        820 => {
            return Some(821);
        }
        821 => {
            return Some(594);
        }
        822 => {
            return Some(823);
        }
        823 => {
            l.v2 = ((l.v336 as i64) as u64);
            l.v448 = ((l.v336 as i64).wrapping_add(512_i64));
            return Some(if (l.v448 != -1_i64) { 824 } else { 826 });
        }
        824 => {
            return Some(299);
        }
        825 => {
            return Some(826);
        }
        826 => {
            return Some(827);
        }
        827 => {
            return Some(if (((l.v2 as i64).wrapping_add(1272_i64)) == -1_i64) { 828 } else { 843 });
        }
        828 => {
            return Some(829);
        }
        829 => {
            l.v443 = -1_i64;
            l.v444 = (((l.v2 as i64).wrapping_add(1120_i64)) as u64);
            l.a1 = ((l.v444 as i64) as u64);
            return Some(if ((l.v444 as i64) == 0_i64) { 830 } else { 832 });
        }
        830 => {
            return Some(848);
        }
        831 => {
            return Some(832);
        }
        832 => {
            return Some(833);
        }
        833 => {
            l.v182 = ((l.v2 as i64).wrapping_add(1112_i64));
            l.v21 = ((24_i64.wrapping_mul((l.a1 as i64))) as u64);
            l.v417 = malloc(&[(24_i64.wrapping_mul((l.a1 as i64)))]);
            return Some(if (l.v417 == 0_i64) { 834 } else { 836 });
        }
        834 => {
            return Some(1032);
        }
        835 => {
            return Some(836);
        }
        836 => {
            l.v183 = ((l.a1 as i64) as u64);
            l.v184 = 0_i64;
            l.a1 = (0_i64 as u64);
            return Some(837);
        }
        837 => {
            return Some(if ((l.v21 as i64) == l.v184) { 838 } else { 840 });
        }
        838 => {
            return Some(841);
        }
        839 => {
            return Some(840);
        }
        _ => None,
    }
}

// split-helper 22/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=840..880
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part21(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let JUMPOUT = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f1a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        840 => {
            let _ = sub_613150(&[0_i64, (l.v182.wrapping_add(8_i64)), (l.v182.wrapping_add(16_i64))]);
            l.v185 = l.v417;
            let _ = ((l.v417.wrapping_add((l.v184.wrapping_add(16_i64)))), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v185.wrapping_add(l.v184)), 0_i64);
            l.v184 = (l.v184 as i64).wrapping_add(24_i64);
            l.v182 = (l.v182 as i64).wrapping_add(24_i64);
            l.v183 = (l.v183 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v183 as i64) != 0_i64) { 837 } else { 841 });
        }
        841 => {
            l.v2 = ((l.v336 as i64) as u64);
            return Some(849);
        }
        842 => {
            return Some(843);
        }
        843 => {
            return Some(844);
        }
        844 => {
            let _ = sub_613150(&[l.v573, ((l.v2 as i64).wrapping_add(1280_i64)), ((l.v2 as i64).wrapping_add(1288_i64))]);
            l.v443 = l.v573;
            l.v444 = (((l.v2 as i64).wrapping_add(1120_i64)) as u64);
            l.a1 = ((l.v444 as i64) as u64);
            return Some(if ((l.v444 as i64) != 0_i64) { 845 } else { 847 });
        }
        845 => {
            return Some(833);
        }
        846 => {
            return Some(847);
        }
        847 => {
            return Some(848);
        }
        848 => {
            l.v417 = 0_i64;
            return Some(849);
        }
        849 => {
            l.v517 = ((l.v2 as i64).wrapping_add(96_i64));
            l.v516 = ((l.v2 as i64).wrapping_add(104_i64));
            l.v515 = ((l.v2 as i64).wrapping_add(112_i64));
            l.v514 = ((l.v2 as i64).wrapping_add(120_i64));
            return Some(if (((l.v2 as i64).wrapping_add(1296_i64)) == -1_i64) { 850 } else { 851 });
        }
        850 => {
            l.v442 = -1_i64;
            return Some(863);
        }
        851 => {
            l.v442 = ((l.v2 as i64).wrapping_add(1312_i64));
            l.a1 = (l.v442 as u64);
            return Some(if (l.v442 != 0_i64) { 852 } else { 861 });
        }
        852 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1304_i64)) as u64);
            l.v21 = ((32_i64.wrapping_mul(l.v442)) as u64);
            l.v414 = malloc(&[(32_i64.wrapping_mul(l.v442))]);
            return Some(if (l.v414 == 0_i64) { 853 } else { 855 });
        }
        853 => {
            return Some(1032);
        }
        854 => {
            return Some(855);
        }
        855 => {
            l.v186 = ((l.a1 as i64) as u64);
            l.v187 = 0_i64;
            l.a1 = (0_i64 as u64);
            return Some(856);
        }
        856 => {
            return Some(if ((l.v21 as i64) == l.v187) { 857 } else { 859 });
        }
        857 => {
            return Some(860);
        }
        858 => {
            return Some(859);
        }
        859 => {
            let _ = sub_6f1a40(&[0_i64, ((l.v4 as i64).wrapping_add(8_i64)), ((l.v4 as i64).wrapping_add(16_i64))]);
            let _ = ((0_i64.wrapping_add(3_i64)), ((l.v4 as i64).wrapping_add(24_i64)));
            let _ = ((l.v414.wrapping_add(l.v187)), 0_i64);
            l.v187 = (l.v187 as i64).wrapping_add(32_i64);
            l.v4 = ((l.v4 as i64).wrapping_add(32_i64) as u64);
            l.v186 = (l.v186 as i64).wrapping_sub(1_i64) as u64;
            return Some(if ((l.v186 as i64) != 0_i64) { 856 } else { 860 });
        }
        860 => {
            l.v2 = ((l.v336 as i64) as u64);
            return Some(862);
        }
        861 => {
            l.v414 = 0_i64;
            return Some(862);
        }
        862 => {
            return Some(863);
        }
        863 => {
            l.v188 = (((l.v2 as i64).wrapping_add(1936_i64)) as i8);
            return Some(match (l.v188 as i64) {
                0_i64 => 865, /* unrecovered variant at 0x6e9820 */
                1_i64 => 867, /* unrecovered variant at 0x6e9820 */
                2_i64 => 868, /* unrecovered variant at 0x6e9820 */
                3_i64 => 869, /* unrecovered variant at 0x6e9820 */
                4_i64 => 872, /* unrecovered variant at 0x6e9820 */
                5_i64 => 873, /* unrecovered variant at 0x6e9820 */
                _ => 881, /* unrecovered default arm at 0x6e9820 */
            });
        }
        864 => {
            return Some(865);
        }
        865 => {
            return Some(881);
        }
        866 => {
            return Some(867);
        }
        867 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1937_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v188 as i64));
            l.v377 = ((l.v2 as i64).wrapping_add(128_i64));
            l.v376 = ((l.v2 as i64).wrapping_add(136_i64));
            l.v375 = ((l.v2 as i64).wrapping_add(144_i64));
            l.v374 = ((l.v2 as i64).wrapping_add(152_i64));
            l.v373 = ((l.v2 as i64).wrapping_add(160_i64));
            l.v372 = ((l.v2 as i64).wrapping_add(168_i64));
            let _ = JUMPOUT(&[7260239_i64]);
            return Some(868);
        }
        868 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1944_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v188 as i64));
            l.v377 = ((l.v2 as i64).wrapping_add(128_i64));
            l.v376 = ((l.v2 as i64).wrapping_add(136_i64));
            l.v375 = ((l.v2 as i64).wrapping_add(144_i64));
            l.v374 = ((l.v2 as i64).wrapping_add(152_i64));
            l.v373 = ((l.v2 as i64).wrapping_add(160_i64));
            l.v372 = ((l.v2 as i64).wrapping_add(168_i64));
            let _ = JUMPOUT(&[7260552_i64]);
            return Some(869);
        }
        869 => {
            return Some(if (((l.v2 as i64).wrapping_add(1960_i64)) != 0_i64) { 870 } else { 871 });
        }
        870 => {
            let _ = malloc(&[((l.v2 as i64).wrapping_add(1960_i64))]);
            let _ = JUMPOUT(&[7260615_i64]);
            return Some(871);
        }
        871 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1960_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), 1_i64);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v188 as i64));
            l.v377 = ((l.v2 as i64).wrapping_add(128_i64));
            l.v376 = ((l.v2 as i64).wrapping_add(136_i64));
            l.v375 = ((l.v2 as i64).wrapping_add(144_i64));
            l.v374 = ((l.v2 as i64).wrapping_add(152_i64));
            l.v373 = ((l.v2 as i64).wrapping_add(160_i64));
            l.v372 = ((l.v2 as i64).wrapping_add(168_i64));
            let _ = JUMPOUT(&[7261004_i64]);
            return Some(872);
        }
        872 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1952_i64)), ((l.v2 as i64).wrapping_add(1960_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v188 as i64));
            l.v377 = ((l.v2 as i64).wrapping_add(128_i64));
            l.v376 = ((l.v2 as i64).wrapping_add(136_i64));
            l.v375 = ((l.v2 as i64).wrapping_add(144_i64));
            l.v374 = ((l.v2 as i64).wrapping_add(152_i64));
            l.v373 = ((l.v2 as i64).wrapping_add(160_i64));
            l.v372 = ((l.v2 as i64).wrapping_add(168_i64));
            let _ = JUMPOUT(&[7260401_i64]);
            return Some(873);
        }
        873 => {
            return Some(if (((l.v2 as i64).wrapping_add(1960_i64)) != 0_i64) { 874 } else { 878 });
        }
        874 => {
            l.v189 = ((l.v2 as i64).wrapping_add(1944_i64));
            return Some(if (l.v189 == 0_i64) { 875 } else { 877 });
        }
        875 => {
            return Some(1303);
        }
        876 => {
            return Some(877);
        }
        877 => {
            let _ = sub_613350(&[0_i64, l.v189, ((l.v2 as i64).wrapping_add(1952_i64))]);
            return Some(879);
        }
        878 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(879);
        }
        879 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(881);
        }
        _ => None,
    }
}

// split-helper 23/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=880..920
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part22(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        880 => {
            return Some(881);
        }
        881 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v188 as i64));
            l.v377 = ((l.v2 as i64).wrapping_add(128_i64));
            l.v376 = ((l.v2 as i64).wrapping_add(136_i64));
            l.v375 = ((l.v2 as i64).wrapping_add(144_i64));
            l.v374 = ((l.v2 as i64).wrapping_add(152_i64));
            l.v373 = ((l.v2 as i64).wrapping_add(160_i64));
            l.v372 = ((l.v2 as i64).wrapping_add(168_i64));
            l.v191 = (((l.v2 as i64).wrapping_add(1968_i64)) as i8);
            return Some(match (l.v191 as i64) {
                0_i64 => 883, /* unrecovered variant at 0x6e9820 */
                1_i64 => 885, /* unrecovered variant at 0x6e9820 */
                2_i64 => 890, /* unrecovered variant at 0x6e9820 */
                3_i64 => 895, /* unrecovered variant at 0x6e9820 */
                4_i64 => 907, /* unrecovered variant at 0x6e9820 */
                5_i64 => 912, /* unrecovered variant at 0x6e9820 */
                _ => 942, /* unrecovered default arm at 0x6e9820 */
            });
        }
        882 => {
            return Some(883);
        }
        883 => {
            return Some(902);
        }
        884 => {
            return Some(885);
        }
        885 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1969_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v191 as i64));
            l.v4 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1320_i64)) == -1_i64) { 886 } else { 888 });
        }
        886 => {
            return Some(920);
        }
        887 => {
            return Some(888);
        }
        888 => {
            return Some(922);
        }
        889 => {
            return Some(890);
        }
        890 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1976_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v191 as i64));
            l.v4 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1320_i64)) == -1_i64) { 891 } else { 893 });
        }
        891 => {
            return Some(920);
        }
        892 => {
            return Some(893);
        }
        893 => {
            return Some(922);
        }
        894 => {
            return Some(895);
        }
        895 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1992_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 896 } else { 900 });
        }
        896 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1984_i64)) as u64);
            l.v192 = malloc(&[((l.v2 as i64).wrapping_add(1992_i64))]);
            return Some(if (l.v192 == 0_i64) { 897 } else { 899 });
        }
        897 => {
            return Some(1031);
        }
        898 => {
            return Some(899);
        }
        899 => {
            l.a1 = (l.v192 as u64);
            let _ = memcpy(&[l.v192, (l.v4 as i64), (l.v21 as i64)]);
            return Some(901);
        }
        900 => {
            l.a1 = (1_i64 as u64);
            return Some(901);
        }
        901 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), (l.a1 as i64));
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(902);
        }
        902 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v191 as i64));
            l.v4 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1320_i64)) != -1_i64) { 903 } else { 905 });
        }
        903 => {
            return Some(922);
        }
        904 => {
            return Some(905);
        }
        905 => {
            return Some(920);
        }
        906 => {
            return Some(907);
        }
        907 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(1984_i64)), ((l.v2 as i64).wrapping_add(1992_i64))]);
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v191 as i64));
            l.v4 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1320_i64)) == -1_i64) { 908 } else { 910 });
        }
        908 => {
            return Some(920);
        }
        909 => {
            return Some(910);
        }
        910 => {
            return Some(922);
        }
        911 => {
            return Some(912);
        }
        912 => {
            return Some(if (((l.v2 as i64).wrapping_add(1992_i64)) != 0_i64) { 913 } else { 917 });
        }
        913 => {
            l.v193 = ((l.v2 as i64).wrapping_add(1976_i64));
            return Some(if (l.v193 == 0_i64) { 914 } else { 916 });
        }
        914 => {
            return Some(1303);
        }
        915 => {
            return Some(916);
        }
        916 => {
            let _ = sub_613350(&[0_i64, l.v193, ((l.v2 as i64).wrapping_add(1984_i64))]);
            return Some(918);
        }
        917 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(918);
        }
        918 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v191 as i64));
            l.v4 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1320_i64)) == -1_i64) { 919 } else { 921 });
        }
        919 => {
            return Some(920);
        }
        _ => None,
    }
}

// split-helper 24/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=920..960
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part23(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        920 => {
            l.v71 = (-1_i64 as u64);
            return Some(929);
        }
        921 => {
            return Some(922);
        }
        922 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1336_i64)) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 923 } else { 927 });
        }
        923 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1328_i64)) as u64);
            l.v21 = ((8_i64.wrapping_mul((l.v71 as i64))) as u64);
            l.v194 = malloc(&[(8_i64.wrapping_mul((l.v71 as i64)))]);
            return Some(if (l.v194 == 0_i64) { 924 } else { 926 });
        }
        924 => {
            return Some(1032);
        }
        925 => {
            return Some(926);
        }
        926 => {
            l.v434 = l.v194;
            let _ = memcpy(&[l.v194, (l.a1 as i64), (8_i64.wrapping_mul((l.v71 as i64)))]);
            return Some(928);
        }
        927 => {
            l.v434 = 8_i64;
            l.v71 = (0_i64 as u64);
            return Some(928);
        }
        928 => {
            return Some(929);
        }
        929 => {
            l.v195 = ((l.v2 as i64).wrapping_add(176_i64));
            l.v513 = ((l.v2 as i64).wrapping_add(184_i64));
            l.v196 = ((l.v2 as i64).wrapping_add(192_i64));
            l.v511 = ((l.v2 as i64).wrapping_add(200_i64));
            l.v510 = ((l.v2 as i64).wrapping_add(208_i64));
            l.v509 = ((l.v2 as i64).wrapping_add(216_i64));
            l.v508 = ((l.v2 as i64).wrapping_add(224_i64));
            l.v507 = ((l.v2 as i64).wrapping_add(232_i64));
            l.v506 = ((l.v2 as i64).wrapping_add(240_i64));
            l.v505 = ((l.v2 as i64).wrapping_add(248_i64));
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1344_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v512 = l.v196;
            return Some(if (!((l.v8 as i64) != 0_i64)) { 930 } else { 937 });
        }
        930 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1360_i64)) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 931 } else { 935 });
        }
        931 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1352_i64)) as u64);
            l.v21 = ((8_i64.wrapping_mul((l.v4 as i64))) as u64);
            l.v197 = malloc(&[(8_i64.wrapping_mul((l.v4 as i64)))]);
            return Some(if (l.v197 == 0_i64) { 932 } else { 934 });
        }
        932 => {
            return Some(1032);
        }
        933 => {
            return Some(934);
        }
        934 => {
            l.v433 = l.v197;
            let _ = memcpy(&[l.v197, (l.a1 as i64), (8_i64.wrapping_mul((l.v4 as i64)))]);
            return Some(936);
        }
        935 => {
            l.v433 = 8_i64;
            l.v4 = (0_i64 as u64);
            return Some(936);
        }
        936 => {
            return Some(937);
        }
        937 => {
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1368_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v504 = ((l.v4 as i64) as u64);
            l.v503 = ((l.v71 as i64) as u64);
            l.v502 = l.v195;
            return Some(if ((l.v8 as i64) != 0_i64) { 938 } else { 939 });
        }
        938 => {
            l.v441 = -1_i64;
            return Some(940);
        }
        939 => {
            let _ = sub_613150(&[l.v575, ((l.v2 as i64).wrapping_add(1376_i64)), ((l.v2 as i64).wrapping_add(1384_i64))]);
            l.v441 = l.v575;
            return Some(940);
        }
        940 => {
            return Some(942);
        }
        941 => {
            return Some(942);
        }
        942 => {
            l.v501 = ((l.v2 as i64).wrapping_add(256_i64));
            l.v500 = ((l.v2 as i64).wrapping_add(264_i64));
            l.v499 = ((l.v2 as i64).wrapping_add(272_i64));
            l.v498 = ((l.v2 as i64).wrapping_add(280_i64));
            l.v497 = ((l.v2 as i64).wrapping_add(288_i64));
            l.v496 = ((l.v2 as i64).wrapping_add(296_i64));
            l.v198 = (((l.v2 as i64).wrapping_add(2000_i64)) as i8);
            return Some(match (l.v198 as i64) {
                0_i64 => 944, /* unrecovered variant at 0x6e9820 */
                1_i64 => 946, /* unrecovered variant at 0x6e9820 */
                2_i64 => 948, /* unrecovered variant at 0x6e9820 */
                3_i64 => 950, /* unrecovered variant at 0x6e9820 */
                4_i64 => 958, /* unrecovered variant at 0x6e9820 */
                5_i64 => 960, /* unrecovered variant at 0x6e9820 */
                _ => 1313, /* unrecovered default arm at 0x6e9820 */
            });
        }
        943 => {
            return Some(944);
        }
        944 => {
            return Some(967);
        }
        945 => {
            return Some(946);
        }
        946 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(2001_i64)));
            return Some(967);
        }
        947 => {
            return Some(948);
        }
        948 => {
            let _ = ((0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(2008_i64)));
            return Some(967);
        }
        949 => {
            return Some(950);
        }
        950 => {
            l.v21 = (((l.v2 as i64).wrapping_add(2024_i64)) as u64);
            return Some(if ((l.v21 as i64) != 0_i64) { 951 } else { 955 });
        }
        951 => {
            l.v4 = (((l.v2 as i64).wrapping_add(2016_i64)) as u64);
            l.v199 = malloc(&[((l.v2 as i64).wrapping_add(2024_i64))]);
            return Some(if (l.v199 == 0_i64) { 952 } else { 954 });
        }
        952 => {
            return Some(1031);
        }
        953 => {
            return Some(954);
        }
        954 => {
            l.v200 = l.v199;
            let _ = memcpy(&[l.v199, (l.v4 as i64), (l.v21 as i64)]);
            return Some(956);
        }
        955 => {
            l.v200 = 1_i64;
            return Some(956);
        }
        956 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (l.v21 as i64));
            let _ = ((0_i64.wrapping_add(2_i64)), l.v200);
            let _ = ((0_i64.wrapping_add(3_i64)), (l.v21 as i64));
            return Some(967);
        }
        957 => {
            return Some(958);
        }
        958 => {
            let _ = sub_613150(&[(0_i64.wrapping_add(1_i64)), ((l.v2 as i64).wrapping_add(2016_i64)), ((l.v2 as i64).wrapping_add(2024_i64))]);
            return Some(967);
        }
        959 => {
            return Some(960);
        }
        _ => None,
    }
}

// split-helper 25/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=960..1000
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part24(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_6f1a40 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        960 => {
            return Some(if (((l.v2 as i64).wrapping_add(2024_i64)) != 0_i64) { 961 } else { 965 });
        }
        961 => {
            l.v201 = ((l.v2 as i64).wrapping_add(2008_i64));
            return Some(if (l.v201 == 0_i64) { 962 } else { 964 });
        }
        962 => {
            return Some(1303);
        }
        963 => {
            return Some(964);
        }
        964 => {
            let _ = sub_613350(&[0_i64, l.v201, ((l.v2 as i64).wrapping_add(2016_i64))]);
            return Some(966);
        }
        965 => {
            let _ = ((0_i64.wrapping_add(0_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), 0_i64);
            return Some(966);
        }
        966 => {
            let _ = ((0_i64.wrapping_add(1_i64)), (0_i64.wrapping_add(0_i64)));
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(1_i64)));
            return Some(967);
        }
        967 => {
            let _ = ((0_i64.wrapping_add(0_i64)), (l.v198 as i64));
            l.v495 = ((l.v2 as i64).wrapping_add(304_i64));
            l.v494 = ((l.v2 as i64).wrapping_add(312_i64));
            l.v339 = (((l.v2 as i64).wrapping_add(2058_i64)) as i8);
            l.v338 = (((l.v2 as i64).wrapping_add(2059_i64)) as i8);
            l.v493 = ((l.v2 as i64).wrapping_add(320_i64));
            l.v492 = ((l.v2 as i64).wrapping_add(328_i64));
            return Some(if (((l.v2 as i64).wrapping_add(1392_i64)) == -1_i64) { 968 } else { 974 });
        }
        968 => {
            l.v51 = (-1_i64 as u64);
            return Some(969);
        }
        969 => {
            return Some(if (((l.v2 as i64).wrapping_add(1416_i64)) == -1_i64) { 970 } else { 973 });
        }
        970 => {
            return Some(971);
        }
        971 => {
            l.v4 = (-1_i64 as u64);
            return Some(1116);
        }
        972 => {
            return Some(973);
        }
        973 => {
            return Some(1099);
        }
        974 => {
            l.v51 = (((l.v2 as i64).wrapping_add(1408_i64)) as u64);
            return Some(if ((l.v51 as i64) != 0_i64) { 975 } else { 1095 });
        }
        975 => {
            l.v202 = ((l.v2 as i64).wrapping_add(1400_i64));
            l.v4 = ((520_i64.wrapping_mul((l.v51 as i64))) as u64);
            l.v413 = malloc(&[(520_i64.wrapping_mul((l.v51 as i64)))]);
            return Some(if (l.v413 != 0_i64) { 976 } else { 1093 });
        }
        976 => {
            l.v203 = (l.v202.wrapping_add((l.v4 as i64)));
            l.v406 = 0_i64;
            l.v204 = ((l.v51 as i64) as u64);
            l.v390 = ((l.v51 as i64) as u64);
            l.v412 = l.v203;
            return Some(977);
        }
        977 => {
            return Some(if true { 978 } else { 1011 });
        }
        978 => {
            return Some(if (l.v202 == l.v203) { 979 } else { 981 });
        }
        979 => {
            return Some(969);
        }
        980 => {
            return Some(981);
        }
        981 => {
            l.v425 = (l.v202.wrapping_add(63_i64));
            l.v4 = ((l.v202.wrapping_add(59_i64)) as u64);
            l.src = l.v202;
            l.v405 = ((l.v204 as i64) as u64);
            l.v424 = ((l.v4 as i64) as u64);
            return Some(if ((l.v4 as i64) != 0_i64) { 982 } else { 986 });
        }
        982 => {
            l.a1 = ((l.v202.wrapping_add(58_i64)) as u64);
            l.v210 = malloc(&[(l.v4 as i64)]);
            return Some(if (l.v210 == 0_i64) { 983 } else { 985 });
        }
        983 => {
            return Some(1033);
        }
        984 => {
            return Some(985);
        }
        985 => {
            l.v404 = l.v210;
            let _ = memcpy(&[l.v210, (l.a1 as i64), (l.v4 as i64)]);
            l.v202 = l.src;
            return Some(987);
        }
        986 => {
            l.v404 = 1_i64;
            return Some(987);
        }
        987 => {
            l.v423 = (l.v202.wrapping_add(64_i64));
            l.v422 = (l.v202 as u64);
            l.v421 = (l.v202.wrapping_add(1_i64));
            l.v420 = (l.v202.wrapping_add(2_i64));
            l.v419 = ((l.v202.wrapping_add(3_i64)) as u64);
            l.v403 = ((l.v202.wrapping_add(4_i64)) as u64);
            l.v402 = (l.v202.wrapping_add(5_i64));
            l.v401 = (l.v202.wrapping_add(6_i64));
            l.v400 = (l.v202.wrapping_add(7_i64));
            l.v211 = -1_i64;
            l.v212 = -1_i64;
            return Some(if ((l.v202.wrapping_add(44_i64)) != -1_i64) { 988 } else { 989 });
        }
        988 => {
            let _ = sub_6f1a40(&[0_i64, (l.v202.wrapping_add(45_i64)), (l.v202.wrapping_add(46_i64))]);
            l.v211 = -1_i64;
            l.v212 = (0_i64.wrapping_add(0_i64));
            return Some(989);
        }
        989 => {
            l.v399 = (l.v202.wrapping_add(8_i64));
            l.v398 = (l.v202.wrapping_add(9_i64));
            l.v397 = (l.v202.wrapping_add(10_i64));
            l.v396 = (l.v202.wrapping_add(11_i64));
            return Some(if ((l.v202.wrapping_add(47_i64)) != -1_i64) { 990 } else { 997 });
        }
        990 => {
            l.v213 = (l.v202.wrapping_add(49_i64));
            return Some(if (l.v213 != 0_i64) { 991 } else { 995 });
        }
        991 => {
            l.v214 = l.v212;
            l.v215 = ((l.v51 as i64) as u64);
            l.v216 = ((l.v71 as i64) as u64);
            l.v217 = (l.v202.wrapping_add(48_i64));
            l.v218 = (l.v202.wrapping_add(49_i64));
            l.a1 = ((8_i64.wrapping_mul(l.v213)) as u64);
            l.v219 = malloc(&[(8_i64.wrapping_mul(l.v213))]);
            return Some(if (l.v219 == 0_i64) { 992 } else { 994 });
        }
        992 => {
            return Some(1034);
        }
        993 => {
            return Some(994);
        }
        994 => {
            l.v450 = l.v219;
            let _ = memcpy(&[l.v219, l.v217, (l.a1 as i64)]);
            l.v202 = l.src;
            l.v71 = ((l.v216 as i64) as u64);
            l.v211 = l.v218;
            l.v51 = ((l.v215 as i64) as u64);
            l.v212 = l.v214;
            l.v2 = ((l.v336 as i64) as u64);
            return Some(996);
        }
        995 => {
            l.v450 = 8_i64;
            l.v211 = 0_i64;
            return Some(996);
        }
        996 => {
            return Some(997);
        }
        997 => {
            l.v395 = l.v211;
            l.v393 = (l.v202.wrapping_add(12_i64));
            l.v392 = (l.v202.wrapping_add(13_i64));
            l.v391 = (l.v202.wrapping_add(14_i64));
            l.v418 = (l.v202.wrapping_add(15_i64));
            l.v557 = (l.v202.wrapping_add(16_i64));
            l.v556 = (l.v202.wrapping_add(17_i64));
            return Some(if ((l.v202.wrapping_add(50_i64)) == -1_i64) { 998 } else { 999 });
        }
        998 => {
            l.v384 = -1_i64;
            return Some(1000);
        }
        999 => {
            let _ = sub_6f1a40(&[0_i64, (l.v202.wrapping_add(51_i64)), (l.v202.wrapping_add(52_i64))]);
            l.v384 = (0_i64.wrapping_add(0_i64));
            return Some(1000);
        }
        _ => None,
    }
}

// split-helper 26/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1000..1040
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part25(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let BUG = |_a: &[i64]| -> i64 { panic!("BUG()") };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_16c973 = |_a: &[i64]| -> i64 { panic!("allocation failed") };
    match pc {
        1000 => {
            l.v555 = (l.v202.wrapping_add(18_i64));
            l.v554 = (l.v202.wrapping_add(19_i64));
            l.v553 = (l.v202.wrapping_add(20_i64));
            l.v552 = (l.v202.wrapping_add(21_i64));
            l.v551 = (l.v202.wrapping_add(22_i64));
            l.v550 = (l.v202.wrapping_add(23_i64));
            l.v549 = (l.v202.wrapping_add(24_i64));
            l.v548 = (l.v202.wrapping_add(25_i64));
            l.v547 = (l.v202.wrapping_add(26_i64));
            l.v546 = (l.v202.wrapping_add(27_i64));
            l.v545 = (l.v202.wrapping_add(28_i64));
            l.v544 = (l.v202.wrapping_add(29_i64));
            l.v543 = (l.v202.wrapping_add(30_i64));
            l.v542 = (l.v202.wrapping_add(31_i64));
            l.v541 = (l.v202.wrapping_add(32_i64));
            l.v540 = (l.v202.wrapping_add(33_i64));
            l.v539 = (l.v202.wrapping_add(34_i64));
            l.v538 = (l.v202.wrapping_add(35_i64));
            l.v537 = (l.v202.wrapping_add(36_i64));
            l.v536 = (l.v202.wrapping_add(37_i64));
            l.v535 = (l.v202.wrapping_add(38_i64));
            l.v534 = (l.v202.wrapping_add(39_i64));
            l.v533 = (l.v202.wrapping_add(40_i64));
            l.v532 = (l.v202.wrapping_add(41_i64));
            l.v531 = (l.v202.wrapping_add(42_i64));
            l.v530 = (l.v202.wrapping_add(43_i64));
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            l.v394 = (l.v202.wrapping_add(62_i64));
            l.v220 = l.v394;
            return Some(if (l.v394 != 0_i64) { 1001 } else { 1003 });
        }
        1001 => {
            return Some(1011);
        }
        1002 => {
            return Some(1003);
        }
        1003 => {
            l.a1 = (8_i64 as u64);
            l.v203 = l.v412;
            return Some(1004);
        }
        1004 => {
            l.v251 = (l.v413.wrapping_add((520_i64.wrapping_mul(l.v406))));
            l.v252 = l.src;
            return Some(if ((l.src.wrapping_add(106_i64)) == 1_i64) { 1005 } else { 1006 });
        }
        1005 => {
            let _ = ((0_i64.wrapping_add(2_i64)), (l.src.wrapping_add(56_i64)));
            let _ = (0_i64, (l.src.wrapping_add(27_i64)));
            l.v205 = 1_i64;
            return Some(1007);
        }
        1006 => {
            l.v205 = 0_i64;
            return Some(1007);
        }
        1007 => {
            l.v206 = ((l.v405 as i64) as u64);
            let _ = (l.v251, (l.v422 as i64));
            let _ = ((l.v251.wrapping_add(1_i64)), l.v421);
            let _ = ((l.v251.wrapping_add(2_i64)), l.v420);
            let _ = ((l.v251.wrapping_add(3_i64)), (l.v419 as i64));
            let _ = ((l.v251.wrapping_add(4_i64)), (l.v403 as i64));
            let _ = ((l.v251.wrapping_add(5_i64)), l.v402);
            let _ = ((l.v251.wrapping_add(6_i64)), l.v401);
            let _ = ((l.v251.wrapping_add(7_i64)), l.v400);
            let _ = ((l.v251.wrapping_add(8_i64)), l.v399);
            let _ = ((l.v251.wrapping_add(9_i64)), l.v398);
            let _ = ((l.v251.wrapping_add(10_i64)), l.v397);
            let _ = ((l.v251.wrapping_add(11_i64)), l.v396);
            let _ = ((l.v251.wrapping_add(12_i64)), l.v393);
            let _ = ((l.v251.wrapping_add(13_i64)), l.v392);
            let _ = ((l.v251.wrapping_add(14_i64)), l.v391);
            let _ = ((l.v251.wrapping_add(15_i64)), l.v418);
            let _ = ((l.v251.wrapping_add(16_i64)), l.v557);
            let _ = ((l.v251.wrapping_add(17_i64)), l.v556);
            let _ = ((l.v251.wrapping_add(18_i64)), l.v555);
            let _ = ((l.v251.wrapping_add(19_i64)), l.v554);
            let _ = ((l.v251.wrapping_add(20_i64)), l.v553);
            let _ = ((l.v251.wrapping_add(21_i64)), l.v552);
            let _ = ((l.v251.wrapping_add(22_i64)), l.v551);
            let _ = ((l.v251.wrapping_add(23_i64)), l.v550);
            let _ = ((l.v251.wrapping_add(24_i64)), l.v549);
            let _ = ((l.v251.wrapping_add(25_i64)), l.v548);
            let _ = ((l.v251.wrapping_add(26_i64)), l.v547);
            let _ = ((l.v251.wrapping_add(27_i64)), l.v546);
            let _ = ((l.v251.wrapping_add(28_i64)), l.v545);
            let _ = ((l.v251.wrapping_add(29_i64)), l.v544);
            let _ = ((l.v251.wrapping_add(30_i64)), l.v543);
            let _ = ((l.v251.wrapping_add(31_i64)), l.v542);
            let _ = ((l.v251.wrapping_add(32_i64)), l.v541);
            let _ = ((l.v251.wrapping_add(33_i64)), l.v540);
            let _ = ((l.v251.wrapping_add(34_i64)), l.v539);
            let _ = ((l.v251.wrapping_add(35_i64)), l.v538);
            let _ = ((l.v251.wrapping_add(36_i64)), l.v537);
            let _ = ((l.v251.wrapping_add(37_i64)), l.v536);
            let _ = ((l.v251.wrapping_add(38_i64)), l.v535);
            let _ = ((l.v251.wrapping_add(39_i64)), l.v534);
            let _ = ((l.v251.wrapping_add(40_i64)), l.v533);
            let _ = ((l.v251.wrapping_add(41_i64)), l.v532);
            let _ = ((l.v251.wrapping_add(42_i64)), l.v531);
            let _ = ((l.v251.wrapping_add(43_i64)), l.v530);
            let _ = ((l.v251.wrapping_add(44_i64)), l.v212);
            let _ = (0_i64, 0_i64);
            let _ = ((l.v251.wrapping_add(360_i64)), 0_i64);
            l.v207 = l.v395;
            let _ = ((l.v251.wrapping_add(47_i64)), l.v395);
            let _ = ((l.v251.wrapping_add(48_i64)), l.v450);
            let _ = ((l.v251.wrapping_add(49_i64)), l.v207);
            let _ = ((l.v251.wrapping_add(50_i64)), l.v384);
            let _ = (0_i64, (0_i64.wrapping_add(1_i64)));
            let _ = (0_i64, 0_i64);
            let _ = ((l.v251.wrapping_add(408_i64)), (0_i64.wrapping_add(1_i64)));
            let _ = ((l.v251.wrapping_add(53_i64)), l.v205);
            let _ = ((l.v251.wrapping_add(27_i64)), 0_i64);
            let _ = ((0_i64.wrapping_add(2_i64)), (0_i64.wrapping_add(2_i64)));
            let _ = ((l.v251.wrapping_add(56_i64)), (0_i64.wrapping_add(2_i64)));
            l.v208 = ((l.v424 as i64) as u64);
            let _ = ((l.v251.wrapping_add(57_i64)), (l.v424 as i64));
            let _ = ((l.v251.wrapping_add(58_i64)), l.v404);
            let _ = ((l.v251.wrapping_add(59_i64)), (l.v208 as i64));
            l.v209 = l.v394;
            let _ = ((l.v251.wrapping_add(60_i64)), l.v394);
            let _ = ((l.v251.wrapping_add(61_i64)), (l.a1 as i64));
            let _ = ((l.v251.wrapping_add(62_i64)), l.v209);
            let _ = ((l.v251.wrapping_add(63_i64)), l.v425);
            let _ = ((l.v251.wrapping_add(64_i64)), l.v423);
            l.v204 = (((l.v206 as i64).wrapping_sub(1_i64)) as u64);
            l.v406 = (l.v406 as i64).wrapping_add(1_i64) as i64;
            l.v202 = (l.v252.wrapping_add(520_i64));
            return Some(if ((l.v204 as i64) == 0_i64) { 1008 } else { 1010 });
        }
        1008 => {
            return Some(969);
        }
        1009 => {
            return Some(1010);
        }
        1010 => {
            return Some(977);
        }
        1011 => {
            l.v449 = l.v212;
            l.v221 = (l.v202.wrapping_add(61_i64));
            l.v350 = (216_i64.wrapping_mul(l.v394));
            l.v222 = malloc(&[(216_i64.wrapping_mul(l.v394))]);
            return Some(if (l.v222 == 0_i64) { 1012 } else { 1014 });
        }
        1012 => {
            return Some(1036);
        }
        1013 => {
            return Some(1014);
        }
        1014 => {
            l.a1 = (l.v222 as u64);
            l.v21 = (0_i64 as u64);
            l.v332 = l.v221;
            l.v223 = l.v220;
            l.v224 = (l.v334 as i64);
            l.v225 = l.v317;
            l.v226 = ((l.v321 as i64) as u64);
            return Some(1015);
        }
        1015 => {
            return Some(if true { 1016 } else { 1092 });
        }
        1016 => {
            l.v321 = ((l.v226 as i64) as u64);
            l.v317 = l.v225;
            let _ = ((l.v334 as i64), l.v224);
            return Some(if (l.v350 == (l.v21 as i64)) { 1017 } else { 1020 });
        }
        1017 => {
            return Some(1018);
        }
        1018 => {
            l.v2 = ((l.v336 as i64) as u64);
            l.v51 = ((l.v390 as i64) as u64);
            l.v203 = l.v412;
            l.v212 = l.v449;
            return Some(1004);
        }
        1019 => {
            return Some(1020);
        }
        1020 => {
            l.v362 = l.v223;
            l.v51 = ((l.v71 as i64) as u64);
            l.v232 = (l.v221.wrapping_add(8_i64));
            l.v364 = 8_i64;
            l.v371 = 8_i64;
            l.v351 = l.v232;
            return Some(if (l.v232 != 0_i64) { 1021 } else { 1025 });
        }
        1021 => {
            l.v4 = ((l.v221.wrapping_add(7_i64)) as u64);
            l.v71 = ((8_i64.wrapping_mul(l.v351)) as u64);
            l.v233 = malloc(&[(8_i64.wrapping_mul(l.v351))]);
            return Some(if (l.v233 == 0_i64) { 1022 } else { 1024 });
        }
        1022 => {
            return Some(1028);
        }
        1023 => {
            return Some(1024);
        }
        1024 => {
            l.v371 = l.v233;
            let _ = memcpy(&[l.v233, (l.v4 as i64), (l.v71 as i64)]);
            return Some(1025);
        }
        1025 => {
            l.v370 = (l.v221.wrapping_add(11_i64));
            return Some(if (l.v370 != 0_i64) { 1026 } else { 1040 });
        }
        1026 => {
            l.v4 = ((l.v221.wrapping_add(10_i64)) as u64);
            l.v71 = ((8_i64.wrapping_mul(l.v370)) as u64);
            l.v234 = malloc(&[(8_i64.wrapping_mul(l.v370))]);
            return Some(if (l.v234 == 0_i64) { 1027 } else { 1039 });
        }
        1027 => {
            return Some(1028);
        }
        1028 => {
            let _ = sub_16c973(&[8_i64, (l.v71 as i64)]);
            return Some(1029);
        }
        1029 => {
            let _ = sub_16c973(&[1_i64, (l.v71 as i64)]);
            return Some(1030);
        }
        1030 => {
            let _ = sub_16c973(&[1_i64, (l.v51 as i64)]);
            return Some(1031);
        }
        1031 => {
            let _ = sub_16c973(&[1_i64, (l.v21 as i64)]);
            return Some(1032);
        }
        1032 => {
            let _ = sub_16c973(&[8_i64, (l.v21 as i64)]);
            return Some(1033);
        }
        1033 => {
            let _ = sub_16c973(&[1_i64, (l.v4 as i64)]);
            return Some(1034);
        }
        1034 => {
            let _ = sub_16c973(&[8_i64, (l.a1 as i64)]);
            return Some(1035);
        }
        1035 => {
            let _ = sub_16c973(&[1_i64, (l.a1 as i64)]);
            return Some(1036);
        }
        1036 => {
            let _ = sub_16c973(&[8_i64, l.v350]);
            return Some(1037);
        }
        1037 => {
            let _ = sub_16c973(&[8_i64, l.v352]);
            return Some(1038);
        }
        1038 => {
            let _ = BUG(&[]);
            return Some(1039);
        }
        1039 => {
            l.v364 = l.v234;
            let _ = memcpy(&[l.v234, (l.v4 as i64), (l.v71 as i64)]);
            return Some(1040);
        }
        _ => None,
    }
}

// split-helper 27/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1040..1080
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part26(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1040 => {
            l.v71 = (-1_i64 as u64);
            l.v8 = ((if ((l.v221.wrapping_add(12_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v363 = -1_i64;
            l.v235 = l.v332;
            return Some(if (!((l.v8 as i64) != 0_i64)) { 1041 } else { 1051 });
        }
        1041 => {
            l.v51 = ((l.v332.wrapping_add(((l.v21 as i64).wrapping_add(112_i64)))) as u64);
            return Some(if ((l.v51 as i64) == 0_i64) { 1042 } else { 1047 });
        }
        1042 => {
            l.v369 = 1_i64;
            l.v51 = (0_i64 as u64);
            l.v363 = 0_i64;
            return Some(if ((l.v221.wrapping_add(15_i64)) == -1_i64) { 1043 } else { 1045 });
        }
        1043 => {
            return Some(1061);
        }
        1044 => {
            return Some(1045);
        }
        1045 => {
            return Some(1053);
        }
        1046 => {
            return Some(1047);
        }
        1047 => {
            l.v4 = ((l.v332.wrapping_add(((l.v21 as i64).wrapping_add(104_i64)))) as u64);
            l.v236 = malloc(&[(l.v332.wrapping_add(((l.v21 as i64).wrapping_add(112_i64))))]);
            return Some(if (l.v236 == 0_i64) { 1048 } else { 1050 });
        }
        1048 => {
            return Some(1030);
        }
        1049 => {
            return Some(1050);
        }
        1050 => {
            l.v369 = l.v236;
            let _ = memcpy(&[l.v236, (l.v4 as i64), (l.v51 as i64)]);
            l.v363 = (l.v51 as i64);
            l.v235 = l.v332;
            return Some(1051);
        }
        1051 => {
            return Some(if ((l.v221.wrapping_add(15_i64)) != -1_i64) { 1052 } else { 1060 });
        }
        1052 => {
            return Some(1053);
        }
        1053 => {
            l.v71 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(136_i64)))) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1054 } else { 1058 });
        }
        1054 => {
            l.v4 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(128_i64)))) as u64);
            l.v237 = malloc(&[(l.v235.wrapping_add(((l.v21 as i64).wrapping_add(136_i64))))]);
            return Some(if (l.v237 == 0_i64) { 1055 } else { 1057 });
        }
        1055 => {
            return Some(1029);
        }
        1056 => {
            return Some(1057);
        }
        1057 => {
            l.v368 = l.v237;
            let _ = memcpy(&[l.v237, (l.v4 as i64), (l.v71 as i64)]);
            let _ = ((l.v334 as i64), (l.v71 as i64));
            l.v235 = l.v332;
            return Some(1059);
        }
        1058 => {
            l.v368 = 1_i64;
            let _ = ((l.v334 as i64), 0_i64);
            l.v71 = (0_i64 as u64);
            return Some(1059);
        }
        1059 => {
            return Some(1060);
        }
        1060 => {
            return Some(1061);
        }
        1061 => {
            l.v385 = ((l.v71 as i64) as u64);
            l.v238 = -1_i64;
            l.v239 = -1_i64;
            return Some(if ((l.v221.wrapping_add(18_i64)) != -1_i64) { 1062 } else { 1069 });
        }
        1062 => {
            l.v71 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(160_i64)))) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1063 } else { 1067 });
        }
        1063 => {
            l.v4 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(152_i64)))) as u64);
            l.v240 = malloc(&[(l.v235.wrapping_add(((l.v21 as i64).wrapping_add(160_i64))))]);
            return Some(if (l.v240 == 0_i64) { 1064 } else { 1066 });
        }
        1064 => {
            return Some(1029);
        }
        1065 => {
            return Some(1066);
        }
        1066 => {
            l.v367 = l.v240;
            let _ = memcpy(&[l.v240, (l.v4 as i64), (l.v71 as i64)]);
            l.v317 = (l.v71 as i64);
            l.v239 = (l.v71 as i64);
            l.v235 = l.v332;
            l.v238 = -1_i64;
            return Some(1068);
        }
        1067 => {
            l.v367 = 1_i64;
            l.v317 = 0_i64;
            l.v239 = 0_i64;
            return Some(1068);
        }
        1068 => {
            return Some(1069);
        }
        1069 => {
            l.v241 = l.v221;
            l.v242 = (l.v221.wrapping_add(1_i64));
            l.v243 = (l.v221.wrapping_add(2_i64));
            l.v244 = (l.v221.wrapping_add(3_i64));
            return Some(if ((l.v221.wrapping_add(21_i64)) != -1_i64) { 1070 } else { 1077 });
        }
        1070 => {
            l.v71 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(184_i64)))) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1071 } else { 1075 });
        }
        1071 => {
            l.v354 = (l.v221.wrapping_add(3_i64));
            l.v355 = l.v243;
            l.v356 = l.v242;
            l.v346 = l.v241;
            l.v360 = l.v239;
            l.v4 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(176_i64)))) as u64);
            l.v245 = malloc(&[(l.v71 as i64)]);
            return Some(if (l.v245 == 0_i64) { 1072 } else { 1074 });
        }
        1072 => {
            return Some(1029);
        }
        1073 => {
            return Some(1074);
        }
        1074 => {
            l.v366 = l.v245;
            let _ = memcpy(&[l.v245, (l.v4 as i64), (l.v71 as i64)]);
            l.v321 = ((l.v71 as i64) as u64);
            l.v238 = (l.v71 as i64);
            l.v235 = l.v332;
            l.v239 = l.v360;
            l.v241 = l.v346;
            l.v242 = l.v356;
            l.v243 = l.v355;
            l.v244 = l.v354;
            return Some(1076);
        }
        1075 => {
            l.v366 = 1_i64;
            l.v321 = (0_i64 as u64);
            l.v238 = 0_i64;
            return Some(1076);
        }
        1076 => {
            return Some(1077);
        }
        1077 => {
            l.v361 = (l.v51 as i64);
            l.v246 = (l.v221.wrapping_add(4_i64));
            l.v247 = (l.v221.wrapping_add(5_i64));
            return Some(if ((l.v221.wrapping_add(24_i64)) == -1_i64) { 1078 } else { 1081 });
        }
        1078 => {
            l.v227 = -1_i64;
            l.v51 = (l.v353 as u64);
            l.v228 = l.v352;
            return Some(1079);
        }
        1079 => {
            l.v229 = l.v362;
            return Some(1088);
        }
        _ => None,
    }
}

// split-helper 28/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1080..1120
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part27(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1080 => {
            return Some(1081);
        }
        1081 => {
            l.v51 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(208_i64)))) as u64);
            return Some(if ((l.v51 as i64) == 0_i64) { 1082 } else { 1084 });
        }
        1082 => {
            l.v228 = 1_i64;
            l.v51 = (0_i64 as u64);
            l.v227 = 0_i64;
            return Some(1079);
        }
        1083 => {
            return Some(1084);
        }
        1084 => {
            l.v352 = (l.v221.wrapping_add(5_i64));
            l.v353 = l.v246;
            l.v354 = l.v244;
            l.v355 = l.v243;
            l.v356 = l.v242;
            l.v347 = l.v241;
            l.v360 = l.v239;
            l.v248 = l.v238;
            l.v4 = ((l.v235.wrapping_add(((l.v21 as i64).wrapping_add(200_i64)))) as u64);
            l.v249 = malloc(&[(l.v51 as i64)]);
            return Some(if (l.v249 == 0_i64) { 1085 } else { 1087 });
        }
        1085 => {
            return Some(1030);
        }
        1086 => {
            return Some(1087);
        }
        1087 => {
            l.v250 = (l.v4 as i64);
            l.v228 = l.v249;
            let _ = memcpy(&[l.v249, l.v250, (l.v51 as i64)]);
            l.v227 = (l.v51 as i64);
            l.v229 = l.v362;
            l.v238 = l.v248;
            l.v239 = l.v360;
            l.v241 = l.v347;
            l.v242 = l.v356;
            l.v243 = l.v355;
            l.v244 = l.v354;
            l.v246 = l.v353;
            l.v247 = l.v352;
            return Some(1088);
        }
        1088 => {
            let _ = (((l.a1 as i64).wrapping_add((l.v21 as i64))), l.v241);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(8_i64)))), l.v242);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(16_i64)))), l.v243);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(24_i64)))), l.v244);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(32_i64)))), l.v246);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(40_i64)))), l.v247);
            l.v230 = l.v351;
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(48_i64)))), l.v351);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(56_i64)))), l.v371);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(64_i64)))), l.v230);
            l.v231 = l.v370;
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(72_i64)))), l.v370);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(80_i64)))), l.v364);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(88_i64)))), l.v231);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(96_i64)))), l.v363);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(104_i64)))), l.v369);
            l.v71 = (l.v361 as u64);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(112_i64)))), l.v361);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(120_i64)))), (l.v385 as i64));
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(128_i64)))), l.v368);
            l.v224 = (l.v334 as i64);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(136_i64)))), (l.v334 as i64));
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(144_i64)))), l.v239);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(152_i64)))), l.v367);
            l.v225 = l.v317;
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(160_i64)))), l.v317);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(168_i64)))), l.v238);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(176_i64)))), l.v366);
            l.v226 = ((l.v321 as i64) as u64);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(184_i64)))), (l.v321 as i64));
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(192_i64)))), l.v227);
            l.v223 = (l.v229.wrapping_sub(1_i64));
            l.v221 = (l.v221 as i64).wrapping_add(27_i64);
            l.v352 = l.v228;
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(200_i64)))), l.v228);
            l.v353 = (l.v51 as i64);
            let _ = (((l.a1 as i64).wrapping_add(((l.v21 as i64).wrapping_add(208_i64)))), (l.v51 as i64));
            l.v21 = ((l.v21 as i64).wrapping_add(216_i64) as u64);
            return Some(if (l.v223 == 0_i64) { 1089 } else { 1091 });
        }
        1089 => {
            return Some(1018);
        }
        1090 => {
            return Some(1091);
        }
        1091 => {
            return Some(1015);
        }
        1092 => {
            return Some(1093);
        }
        1093 => {
            return Some(280);
        }
        1094 => {
            return Some(1095);
        }
        1095 => {
            l.v413 = 0_i64;
            l.v51 = (0_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1416_i64)) == -1_i64) { 1096 } else { 1098 });
        }
        1096 => {
            return Some(971);
        }
        1097 => {
            return Some(1098);
        }
        1098 => {
            return Some(1099);
        }
        1099 => {
            l.v421 = ((l.v2 as i64).wrapping_add(1488_i64));
            l.a1 = (((l.v2 as i64).wrapping_add(1432_i64)) as u64);
            l.v253 = 1_i64;
            l.v4 = (1_i64 as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 1100 } else { 1104 });
        }
        1100 => {
            l.v254 = ((l.v2 as i64).wrapping_add(1424_i64));
            l.v255 = malloc(&[((l.v2 as i64).wrapping_add(1432_i64))]);
            return Some(if (l.v255 == 0_i64) { 1101 } else { 1103 });
        }
        1101 => {
            return Some(1035);
        }
        1102 => {
            return Some(1103);
        }
        1103 => {
            l.v4 = (l.v255 as u64);
            let _ = memcpy(&[l.v255, l.v254, (l.a1 as i64)]);
            l.v253 = 1_i64;
            return Some(1104);
        }
        1104 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1456_i64)) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1105 } else { 1109 });
        }
        1105 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1448_i64)) as u64);
            l.v256 = malloc(&[((l.v2 as i64).wrapping_add(1456_i64))]);
            return Some(if (l.v256 == 0_i64) { 1106 } else { 1108 });
        }
        1106 => {
            return Some(1029);
        }
        1107 => {
            return Some(1108);
        }
        1108 => {
            l.v257 = (l.v21 as i64);
            l.v258 = l.v256;
            let _ = memcpy(&[l.v256, l.v257, (l.v71 as i64)]);
            l.v253 = l.v258;
            return Some(1109);
        }
        1109 => {
            l.v420 = l.v253;
            l.v419 = ((l.v4 as i64) as u64);
            l.v4 = ((l.a1 as i64) as u64);
            l.a1 = (((l.v2 as i64).wrapping_add(1480_i64)) as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 1110 } else { 1114 });
        }
        1110 => {
            l.v259 = ((l.v2 as i64).wrapping_add(1472_i64));
            l.v260 = malloc(&[((l.v2 as i64).wrapping_add(1480_i64))]);
            return Some(if (l.v260 == 0_i64) { 1111 } else { 1113 });
        }
        1111 => {
            return Some(1035);
        }
        1112 => {
            return Some(1113);
        }
        1113 => {
            l.v402 = l.v260;
            l.v403 = ((l.a1 as i64) as u64);
            let _ = memcpy(&[l.v260, l.v259, (l.a1 as i64)]);
            return Some(1115);
        }
        1114 => {
            l.v402 = 1_i64;
            l.v403 = (0_i64 as u64);
            return Some(1115);
        }
        1115 => {
            return Some(1116);
        }
        1116 => {
            l.v333 = ((l.v71 as i64) as u64);
            l.a1 = (((l.v2 as i64).wrapping_add(336_i64)) as u64);
            l.v351 = ((l.v2 as i64).wrapping_add(344_i64));
            l.v335 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1496_i64)) == -1_i64) { 1117 } else { 1122 });
        }
        1117 => {
            l.v361 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1520_i64)) == -1_i64) { 1118 } else { 1120 });
        }
        1118 => {
            return Some(1136);
        }
        1119 => {
            return Some(1120);
        }
        _ => None,
    }
}

// split-helper 29/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1120..1160
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part28(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613150 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1120 => {
            return Some(1127);
        }
        1121 => {
            return Some(1122);
        }
        1122 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1512_i64)) as u64);
            return Some(if ((l.v71 as i64) == 0_i64) { 1123 } else { 1129 });
        }
        1123 => {
            l.v401 = 1_i64;
            l.v361 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1520_i64)) == -1_i64) { 1124 } else { 1126 });
        }
        1124 => {
            return Some(1136);
        }
        1125 => {
            return Some(1126);
        }
        1126 => {
            return Some(1127);
        }
        1127 => {
            let _ = sub_613150(&[l.v577, ((l.v2 as i64).wrapping_add(1528_i64)), ((l.v2 as i64).wrapping_add(1536_i64))]);
            l.v335 = l.v577;
            return Some(1136);
        }
        1128 => {
            return Some(1129);
        }
        1129 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1504_i64)) as u64);
            l.v261 = malloc(&[((l.v2 as i64).wrapping_add(1512_i64))]);
            return Some(if (l.v261 == 0_i64) { 1130 } else { 1132 });
        }
        1130 => {
            return Some(1029);
        }
        1131 => {
            return Some(1132);
        }
        1132 => {
            l.v401 = l.v261;
            l.v361 = (l.v71 as i64);
            let _ = memcpy(&[l.v261, (l.v21 as i64), (l.v71 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(1520_i64)) != -1_i64) { 1133 } else { 1135 });
        }
        1133 => {
            return Some(1127);
        }
        1134 => {
            return Some(1135);
        }
        1135 => {
            return Some(1136);
        }
        1136 => {
            l.v371 = (l.a1 as i64);
            l.v262 = ((l.v2 as i64).wrapping_add(352_i64));
            l.v364 = ((l.v2 as i64).wrapping_add(360_i64));
            l.v370 = ((l.v2 as i64).wrapping_add(368_i64));
            l.v363 = ((l.v2 as i64).wrapping_add(376_i64));
            l.v362 = ((l.v2 as i64).wrapping_add(384_i64));
            l.v385 = (((l.v2 as i64).wrapping_add(392_i64)) as u64);
            l.v320 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1544_i64)) == -1_i64) { 1137 } else { 1141 });
        }
        1137 => {
            l.v369 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1568_i64)) == -1_i64) { 1138 } else { 1140 });
        }
        1138 => {
            return Some(1161);
        }
        1139 => {
            return Some(1140);
        }
        1140 => {
            return Some(1154);
        }
        1141 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1560_i64)) as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 1142 } else { 1149 });
        }
        1142 => {
            l.v263 = ((l.v2 as i64).wrapping_add(1552_i64));
            l.v264 = malloc(&[((l.v2 as i64).wrapping_add(1560_i64))]);
            return Some(if (l.v264 == 0_i64) { 1143 } else { 1145 });
        }
        1143 => {
            return Some(1035);
        }
        1144 => {
            return Some(1145);
        }
        1145 => {
            l.v400 = l.v264;
            let _ = memcpy(&[l.v264, l.v263, (l.a1 as i64)]);
            l.v369 = (l.a1 as i64);
            return Some(if (((l.v2 as i64).wrapping_add(1568_i64)) == -1_i64) { 1146 } else { 1148 });
        }
        1146 => {
            return Some(1161);
        }
        1147 => {
            return Some(1148);
        }
        1148 => {
            return Some(1153);
        }
        1149 => {
            l.v400 = 1_i64;
            l.v369 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1568_i64)) == -1_i64) { 1150 } else { 1152 });
        }
        1150 => {
            return Some(1161);
        }
        1151 => {
            return Some(1152);
        }
        1152 => {
            return Some(1153);
        }
        1153 => {
            return Some(1154);
        }
        1154 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1584_i64)) as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 1155 } else { 1159 });
        }
        1155 => {
            l.v265 = ((l.v2 as i64).wrapping_add(1576_i64));
            l.v266 = malloc(&[((l.v2 as i64).wrapping_add(1584_i64))]);
            return Some(if (l.v266 == 0_i64) { 1156 } else { 1158 });
        }
        1156 => {
            return Some(1035);
        }
        1157 => {
            return Some(1158);
        }
        1158 => {
            l.v399 = l.v266;
            l.v320 = (l.a1 as i64);
            let _ = memcpy(&[l.v266, l.v265, (l.a1 as i64)]);
            return Some(1160);
        }
        1159 => {
            l.v399 = 1_i64;
            l.v320 = 0_i64;
            return Some(1160);
        }
        _ => None,
    }
}

// split-helper 30/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1160..1200
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part29(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1160 => {
            return Some(1161);
        }
        1161 => {
            l.v368 = l.v262;
            l.v267 = ((l.v2 as i64).wrapping_add(400_i64));
            l.v366 = ((l.v2 as i64).wrapping_add(408_i64));
            l.v360 = ((l.v2 as i64).wrapping_add(416_i64));
            l.v348 = ((l.v2 as i64).wrapping_add(424_i64));
            l.v268 = ((l.v2 as i64).wrapping_add(432_i64));
            l.v356 = l.v268;
            l.v355 = ((l.v2 as i64).wrapping_add(440_i64));
            l.a1 = (-1_i64 as u64);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1592_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v367 = l.v267;
            return Some(if ((l.v8 as i64) != 0_i64) { 1162 } else { 1166 });
        }
        1162 => {
            l.v354 = -1_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1616_i64)) == -1_i64) { 1163 } else { 1165 });
        }
        1163 => {
            return Some(1174);
        }
        1164 => {
            return Some(1165);
        }
        1165 => {
            return Some(1183);
        }
        1166 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1608_i64)) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1167 } else { 1179 });
        }
        1167 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1600_i64)) as u64);
            l.v269 = malloc(&[((l.v2 as i64).wrapping_add(1608_i64))]);
            return Some(if (l.v269 == 0_i64) { 1168 } else { 1170 });
        }
        1168 => {
            return Some(1029);
        }
        1169 => {
            return Some(1170);
        }
        1170 => {
            l.v398 = l.v269;
            let _ = memcpy(&[l.v269, (l.v21 as i64), (l.v71 as i64)]);
            l.v354 = (l.v71 as i64);
            return Some(if (((l.v2 as i64).wrapping_add(1616_i64)) != -1_i64) { 1171 } else { 1173 });
        }
        1171 => {
            return Some(1184);
        }
        1172 => {
            return Some(1173);
        }
        1173 => {
            return Some(1174);
        }
        1174 => {
            return Some(if (((l.v2 as i64).wrapping_add(1640_i64)) == -1_i64) { 1175 } else { 1177 });
        }
        1175 => {
            return Some(1192);
        }
        1176 => {
            return Some(1177);
        }
        1177 => {
            return Some(1198);
        }
        1178 => {
            return Some(1179);
        }
        1179 => {
            l.v398 = 1_i64;
            l.v354 = 0_i64;
            return Some(if (((l.v2 as i64).wrapping_add(1616_i64)) == -1_i64) { 1180 } else { 1182 });
        }
        1180 => {
            return Some(1174);
        }
        1181 => {
            return Some(1182);
        }
        1182 => {
            return Some(1183);
        }
        1183 => {
            return Some(1184);
        }
        1184 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1632_i64)) as u64);
            return Some(if ((l.a1 as i64) != 0_i64) { 1185 } else { 1194 });
        }
        1185 => {
            l.v270 = ((l.v2 as i64).wrapping_add(1624_i64));
            l.v271 = malloc(&[((l.v2 as i64).wrapping_add(1632_i64))]);
            return Some(if (l.v271 == 0_i64) { 1186 } else { 1188 });
        }
        1186 => {
            return Some(1035);
        }
        1187 => {
            return Some(1188);
        }
        1188 => {
            l.v397 = l.v271;
            let _ = memcpy(&[l.v271, l.v270, (l.a1 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(1640_i64)) != -1_i64) { 1189 } else { 1191 });
        }
        1189 => {
            return Some(1198);
        }
        1190 => {
            return Some(1191);
        }
        1191 => {
            return Some(1192);
        }
        1192 => {
            l.v323 = -1_i64;
            l.v350 = -1_i64;
            return Some(1205);
        }
        1193 => {
            return Some(1194);
        }
        1194 => {
            l.v397 = 1_i64;
            l.a1 = (0_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1640_i64)) == -1_i64) { 1195 } else { 1197 });
        }
        1195 => {
            return Some(1192);
        }
        1196 => {
            return Some(1197);
        }
        1197 => {
            return Some(1198);
        }
        1198 => {
            l.v323 = -1_i64;
            l.v71 = (((l.v2 as i64).wrapping_add(1656_i64)) as u64);
            return Some(if ((l.v71 as i64) != 0_i64) { 1199 } else { 1203 });
        }
        1199 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1648_i64)) as u64);
            l.v272 = malloc(&[((l.v2 as i64).wrapping_add(1656_i64))]);
            return Some(if (l.v272 == 0_i64) { 1200 } else { 1202 });
        }
        _ => None,
    }
}

// split-helper 31/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1200..1240
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part30(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1200 => {
            return Some(1029);
        }
        1201 => {
            return Some(1202);
        }
        1202 => {
            l.v396 = l.v272;
            l.v350 = (l.v71 as i64);
            let _ = memcpy(&[l.v272, (l.v21 as i64), (l.v71 as i64)]);
            return Some(1204);
        }
        1203 => {
            l.v396 = 1_i64;
            l.v350 = 0_i64;
            return Some(1204);
        }
        1204 => {
            return Some(1205);
        }
        1205 => {
            l.v352 = (((((l.v352 as i64) >> 8) << 8) | ((((l.v2 as i64).wrapping_add(2060_i64)) as u8) as i64)));
            l.src = ((l.v2 as i64).wrapping_add(448_i64));
            l.v406 = ((l.v2 as i64).wrapping_add(456_i64));
            l.v405 = (((l.v2 as i64).wrapping_add(464_i64)) as u64);
            l.v425 = ((l.v2 as i64).wrapping_add(472_i64));
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1664_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v353 = (l.v4 as i64);
            l.v390 = ((l.v51 as i64) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 1206 } else { 1211 });
        }
        1206 => {
            l.v51 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1688_i64)) != -1_i64) { 1207 } else { 1209 });
        }
        1207 => {
            return Some(1228);
        }
        1208 => {
            return Some(1209);
        }
        1209 => {
            return Some(1216);
        }
        1210 => {
            return Some(1211);
        }
        1211 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1680_i64)) as u64);
            return Some(if ((l.v71 as i64) == 0_i64) { 1212 } else { 1221 });
        }
        1212 => {
            l.v395 = 1_i64;
            l.v323 = 0_i64;
            l.v51 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1688_i64)) != -1_i64) { 1213 } else { 1215 });
        }
        1213 => {
            return Some(1228);
        }
        1214 => {
            return Some(1215);
        }
        1215 => {
            return Some(1216);
        }
        1216 => {
            l.v4 = (-1_i64 as u64);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1712_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v424 = ((l.a1 as i64) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 1217 } else { 1219 });
        }
        1217 => {
            return Some(1247);
        }
        1218 => {
            return Some(1219);
        }
        1219 => {
            return Some(1239);
        }
        1220 => {
            return Some(1221);
        }
        1221 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1672_i64)) as u64);
            l.v273 = malloc(&[((l.v2 as i64).wrapping_add(1680_i64))]);
            return Some(if (l.v273 == 0_i64) { 1222 } else { 1224 });
        }
        1222 => {
            return Some(1029);
        }
        1223 => {
            return Some(1224);
        }
        1224 => {
            l.v395 = l.v273;
            l.v323 = (l.v71 as i64);
            let _ = memcpy(&[l.v273, (l.v21 as i64), (l.v71 as i64)]);
            l.v51 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1688_i64)) == -1_i64) { 1225 } else { 1227 });
        }
        1225 => {
            return Some(1216);
        }
        1226 => {
            return Some(1227);
        }
        1227 => {
            return Some(1228);
        }
        1228 => {
            l.v4 = (((l.v2 as i64).wrapping_add(1704_i64)) as u64);
            return Some(if ((l.v4 as i64) == 0_i64) { 1229 } else { 1234 });
        }
        1229 => {
            l.v384 = 1_i64;
            l.v4 = (0_i64 as u64);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1712_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v424 = ((l.a1 as i64) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 1230 } else { 1232 });
        }
        1230 => {
            return Some(1247);
        }
        1231 => {
            return Some(1232);
        }
        1232 => {
            return Some(1239);
        }
        1233 => {
            return Some(1234);
        }
        1234 => {
            l.v274 = ((l.v2 as i64).wrapping_add(1696_i64));
            l.v275 = malloc(&[((l.v2 as i64).wrapping_add(1704_i64))]);
            return Some(if (l.v275 == 0_i64) { 1235 } else { 1237 });
        }
        1235 => {
            return Some(1033);
        }
        1236 => {
            return Some(1237);
        }
        1237 => {
            l.v384 = l.v275;
            let _ = memcpy(&[l.v275, l.v274, (l.v4 as i64)]);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1712_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v424 = ((l.a1 as i64) as u64);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 1238 } else { 1246 });
        }
        1238 => {
            return Some(1239);
        }
        1239 => {
            l.v51 = (((l.v2 as i64).wrapping_add(1728_i64)) as u64);
            return Some(if ((l.v51 as i64) != 0_i64) { 1240 } else { 1244 });
        }
        _ => None,
    }
}

// split-helper 32/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1240..1280
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part31(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1240 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1720_i64)) as u64);
            l.v276 = malloc(&[((l.v2 as i64).wrapping_add(1728_i64))]);
            return Some(if (l.v276 == 0_i64) { 1241 } else { 1243 });
        }
        1241 => {
            return Some(1030);
        }
        1242 => {
            return Some(1243);
        }
        1243 => {
            l.v394 = l.v276;
            let _ = memcpy(&[l.v276, (l.v21 as i64), (l.v51 as i64)]);
            return Some(1245);
        }
        1244 => {
            l.v394 = 1_i64;
            l.v51 = (0_i64 as u64);
            return Some(1245);
        }
        1245 => {
            return Some(1246);
        }
        1246 => {
            return Some(1247);
        }
        1247 => {
            l.v277 = ((l.v2 as i64).wrapping_add(480_i64));
            l.v423 = ((l.v2 as i64).wrapping_add(488_i64));
            l.a1 = (-1_i64 as u64);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1736_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v404 = l.v277;
            return Some(if ((l.v8 as i64) != 0_i64) { 1248 } else { 1253 });
        }
        1248 => {
            l.v21 = (-1_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1760_i64)) != -1_i64) { 1249 } else { 1251 });
        }
        1249 => {
            return Some(1270);
        }
        1250 => {
            return Some(1251);
        }
        1251 => {
            return Some(1258);
        }
        1252 => {
            return Some(1253);
        }
        1253 => {
            l.v21 = (((l.v2 as i64).wrapping_add(1752_i64)) as u64);
            return Some(if ((l.v21 as i64) == 0_i64) { 1254 } else { 1263 });
        }
        1254 => {
            l.v393 = 1_i64;
            l.v21 = (0_i64 as u64);
            return Some(if (((l.v2 as i64).wrapping_add(1760_i64)) != -1_i64) { 1255 } else { 1257 });
        }
        1255 => {
            return Some(1270);
        }
        1256 => {
            return Some(1257);
        }
        1257 => {
            return Some(1258);
        }
        1258 => {
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1784_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v422 = ((l.v4 as i64) as u64);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 1259 } else { 1261 });
        }
        1259 => {
            return Some(1287);
        }
        1260 => {
            return Some(1261);
        }
        1261 => {
            return Some(1275);
        }
        1262 => {
            return Some(1263);
        }
        1263 => {
            l.v278 = ((l.v2 as i64).wrapping_add(1744_i64));
            l.v279 = malloc(&[((l.v2 as i64).wrapping_add(1752_i64))]);
            return Some(if (l.v279 == 0_i64) { 1264 } else { 1266 });
        }
        1264 => {
            return Some(1031);
        }
        1265 => {
            return Some(1266);
        }
        1266 => {
            l.v393 = l.v279;
            let _ = memcpy(&[l.v279, l.v278, (l.v21 as i64)]);
            return Some(if (((l.v2 as i64).wrapping_add(1760_i64)) == -1_i64) { 1267 } else { 1269 });
        }
        1267 => {
            return Some(1258);
        }
        1268 => {
            return Some(1269);
        }
        1269 => {
            return Some(1270);
        }
        1270 => {
            l.a1 = (((l.v2 as i64).wrapping_add(1776_i64)) as u64);
            return Some(if ((l.a1 as i64) == 0_i64) { 1271 } else { 1280 });
        }
        1271 => {
            l.v392 = 1_i64;
            l.a1 = (0_i64 as u64);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1784_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v422 = ((l.v4 as i64) as u64);
            return Some(if (!((l.v8 as i64) != 0_i64)) { 1272 } else { 1274 });
        }
        1272 => {
            return Some(1287);
        }
        1273 => {
            return Some(1274);
        }
        1274 => {
            return Some(1275);
        }
        1275 => {
            l.v71 = (-1_i64 as u64);
            l.v284 = ((l.v2 as i64).wrapping_add(496_i64));
            l.v285 = ((l.v2 as i64).wrapping_add(504_i64));
            return Some(if (((l.v2 as i64).wrapping_add(2048_i64)) != 0_i64) { 1276 } else { 1278 });
        }
        1276 => {
            return Some(1301);
        }
        1277 => {
            return Some(1278);
        }
        1278 => {
            return Some(1292);
        }
        1279 => {
            return Some(1280);
        }
        _ => None,
    }
}

// split-helper 33/33 | addr=0x6e9820 | source=crates/kr-data/src/fetch.rs:? | blocks=1280..1315
#[inline(never)]
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
fn sub_6e9820_part32(l: &mut Locals6E9820, pc: usize) -> Option<usize> {
    #[allow(non_snake_case)] let _InterlockedIncrement64 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let malloc = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let memcpy = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_1726b0 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    #[allow(non_snake_case)] let sub_613350 = |_a: &[i64]| -> i64 { let mut _r = 0_i64; for &v in _a { _r ^= v; } _r };
    match pc {
        1280 => {
            l.v280 = ((l.v2 as i64).wrapping_add(1768_i64));
            l.v281 = malloc(&[((l.v2 as i64).wrapping_add(1776_i64))]);
            return Some(if (l.v281 == 0_i64) { 1281 } else { 1283 });
        }
        1281 => {
            return Some(1035);
        }
        1282 => {
            return Some(1283);
        }
        1283 => {
            l.v392 = l.v281;
            let _ = memcpy(&[l.v281, l.v280, (l.a1 as i64)]);
            l.v8 = ((if (((l.v2 as i64).wrapping_add(1784_i64)) == -1_i64) { 1_i64 } else { 0_i64 }) != 0_i64);
            l.v422 = ((l.v4 as i64) as u64);
            return Some(if ((l.v8 as i64) != 0_i64) { 1284 } else { 1286 });
        }
        1284 => {
            return Some(1275);
        }
        1285 => {
            return Some(1286);
        }
        1286 => {
            return Some(1287);
        }
        1287 => {
            l.v71 = (((l.v2 as i64).wrapping_add(1800_i64)) as u64);
            return Some(if ((l.v71 as i64) == 0_i64) { 1288 } else { 1294 });
        }
        1288 => {
            l.v391 = 1_i64;
            l.v71 = (0_i64 as u64);
            l.v284 = ((l.v2 as i64).wrapping_add(496_i64));
            l.v285 = ((l.v2 as i64).wrapping_add(504_i64));
            return Some(if (((l.v2 as i64).wrapping_add(2048_i64)) != 0_i64) { 1289 } else { 1291 });
        }
        1289 => {
            return Some(1301);
        }
        1290 => {
            return Some(1291);
        }
        1291 => {
            return Some(1292);
        }
        1292 => {
            let _ = ((l.v558 as i64), 0_i64);
            l.v559 = 0_i64;
            return Some(1305);
        }
        1293 => {
            return Some(1294);
        }
        1294 => {
            l.v282 = ((l.v2 as i64).wrapping_add(1792_i64));
            l.v283 = malloc(&[(l.v71 as i64)]);
            return Some(if (l.v283 == 0_i64) { 1295 } else { 1297 });
        }
        1295 => {
            return Some(1029);
        }
        1296 => {
            return Some(1297);
        }
        1297 => {
            l.v391 = l.v283;
            let _ = memcpy(&[l.v283, l.v282, (l.v71 as i64)]);
            l.v2 = ((l.v336 as i64) as u64);
            l.v284 = ((l.v336 as i64).wrapping_add(496_i64));
            l.v285 = ((l.v336 as i64).wrapping_add(504_i64));
            return Some(if (((l.v336 as i64).wrapping_add(2048_i64)) == 0_i64) { 1298 } else { 1300 });
        }
        1298 => {
            return Some(1292);
        }
        1299 => {
            return Some(1300);
        }
        1300 => {
            return Some(1301);
        }
        1301 => {
            l.v286 = ((l.v2 as i64).wrapping_add(2032_i64));
            return Some(if (l.v286 == 0_i64) { 1302 } else { 1304 });
        }
        1302 => {
            return Some(1303);
        }
        1303 => {
            let _ = sub_1726b0(&[0_i64]);
            return Some(1304);
        }
        1304 => {
            l.v287 = ((l.v2 as i64).wrapping_add(2040_i64));
            l.v418 = l.v285;
            let _ = sub_613350(&[(l.v558 as i64), l.v286, l.v287]);
            l.v285 = l.v418;
            return Some(1305);
        }
        1305 => {
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v358 = ((l.v365.wrapping_add(4_i64)) as i128);
            let _ = (0_i64, l.v365);
            l.v408 = ((l.v456 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, l.v561);
            l.v430 = ((l.v561.wrapping_add(4_i64)) as i128);
            l.v572 = ((l.v574 as i64) as i128);
            let _ = (0_i64, 0_i64);
            let _ = (0_i64, 0_i64);
            l.v571 = ((l.v576 as i64) as i128);
            let _ = (0_i64, 0_i64);
            l.v570 = ((l.v578 as i64) as i128);
            l.result = ((l.v2 as i64).wrapping_add(2064_i64));
            return Some(if (l.result != 0_i64) { 1306 } else { 1310 });
        }
        1306 => {
            l.v289 = _InterlockedIncrement64(&[l.result]);
            l.v290 = l.v383;
            l.v291 = l.v389;
            l.v292 = l.v445;
            l.v293 = l.v388;
            l.v294 = l.v387;
            l.v295 = ((l.v560 as i64) as i128);
            l.v296 = ((l.v444 as i64) as u64);
            return Some(if (l.v289 <= 0_i64) { 1307 } else { 1309 });
        }
        1307 => {
            return Some(1038);
        }
        1308 => {
            return Some(1309);
        }
        1309 => {
            l.v268 = ((l.v336 as i64).wrapping_add(2072_i64));
            return Some(1311);
        }
        1310 => {
            l.v290 = l.v383;
            l.v291 = l.v389;
            l.v292 = l.v445;
            l.v293 = l.v388;
            l.v294 = l.v387;
            l.v295 = ((l.v560 as i64) as i128);
            l.v296 = ((l.v444 as i64) as u64);
            return Some(1311);
        }
        1311 => {
            l.v297 = l.v527;
            let _ = (l.v527, l.v525);
            let _ = ((l.v297.wrapping_add(1_i64)), l.v524);
            let _ = ((l.v297.wrapping_add(2_i64)), l.v523);
            let _ = ((l.v297.wrapping_add(3_i64)), l.v522);
            let _ = ((l.v297.wrapping_add(4_i64)), l.v521);
            let _ = ((l.v297.wrapping_add(5_i64)), l.v520);
            let _ = ((l.v297.wrapping_add(6_i64)), l.v381);
            let _ = ((l.v297.wrapping_add(7_i64)), l.v380);
            let _ = ((l.v297.wrapping_add(8_i64)), l.v379);
            let _ = ((l.v297.wrapping_add(9_i64)), l.v378);
            let _ = ((l.v297.wrapping_add(10_i64)), l.v519);
            let _ = ((l.v297.wrapping_add(11_i64)), l.v518);
            let _ = ((l.v297.wrapping_add(12_i64)), l.v517);
            let _ = ((l.v297.wrapping_add(13_i64)), l.v516);
            let _ = ((l.v297.wrapping_add(14_i64)), l.v515);
            let _ = ((l.v297.wrapping_add(15_i64)), l.v514);
            let _ = ((l.v297.wrapping_add(16_i64)), l.v377);
            let _ = ((l.v297.wrapping_add(17_i64)), l.v376);
            let _ = ((l.v297.wrapping_add(18_i64)), l.v375);
            let _ = ((l.v297.wrapping_add(19_i64)), l.v374);
            let _ = ((l.v297.wrapping_add(20_i64)), l.v373);
            let _ = ((l.v297.wrapping_add(21_i64)), l.v372);
            let _ = ((l.v297.wrapping_add(22_i64)), l.v502);
            let _ = ((l.v297.wrapping_add(23_i64)), l.v513);
            let _ = ((l.v297.wrapping_add(24_i64)), l.v512);
            let _ = ((l.v297.wrapping_add(25_i64)), l.v511);
            let _ = ((l.v297.wrapping_add(26_i64)), l.v510);
            let _ = ((l.v297.wrapping_add(27_i64)), l.v509);
            let _ = ((l.v297.wrapping_add(28_i64)), l.v508);
            let _ = ((l.v297.wrapping_add(29_i64)), l.v507);
            let _ = ((l.v297.wrapping_add(30_i64)), l.v506);
            let _ = ((l.v297.wrapping_add(31_i64)), l.v505);
            let _ = ((l.v297.wrapping_add(32_i64)), l.v501);
            let _ = ((l.v297.wrapping_add(33_i64)), l.v500);
            let _ = ((l.v297.wrapping_add(34_i64)), l.v499);
            let _ = ((l.v297.wrapping_add(35_i64)), l.v498);
            let _ = ((l.v297.wrapping_add(36_i64)), l.v497);
            let _ = ((l.v297.wrapping_add(37_i64)), l.v496);
            let _ = ((l.v297.wrapping_add(38_i64)), l.v495);
            let _ = ((l.v297.wrapping_add(39_i64)), l.v494);
            let _ = ((l.v297.wrapping_add(40_i64)), l.v493);
            let _ = ((l.v297.wrapping_add(41_i64)), l.v492);
            let _ = ((l.v297.wrapping_add(42_i64)), l.v371);
            let _ = ((l.v297.wrapping_add(43_i64)), l.v351);
            let _ = ((l.v297.wrapping_add(44_i64)), l.v368);
            let _ = ((l.v297.wrapping_add(45_i64)), l.v364);
            let _ = ((l.v297.wrapping_add(46_i64)), l.v370);
            let _ = ((l.v297.wrapping_add(47_i64)), l.v363);
            let _ = ((l.v297.wrapping_add(48_i64)), l.v362);
            let _ = ((l.v297.wrapping_add(49_i64)), (l.v385 as i64));
            let _ = ((l.v297.wrapping_add(50_i64)), l.v367);
            let _ = ((l.v297.wrapping_add(51_i64)), l.v366);
            let _ = ((l.v297.wrapping_add(52_i64)), l.v360);
            let _ = ((l.v297.wrapping_add(53_i64)), l.v348);
            let _ = ((l.v297.wrapping_add(54_i64)), l.v356);
            let _ = ((l.v297.wrapping_add(55_i64)), l.v355);
            let _ = ((l.v297.wrapping_add(56_i64)), l.src);
            let _ = ((l.v297.wrapping_add(57_i64)), l.v406);
            let _ = ((l.v297.wrapping_add(58_i64)), (l.v405 as i64));
            let _ = ((l.v297.wrapping_add(59_i64)), l.v425);
            let _ = ((l.v297.wrapping_add(60_i64)), l.v404);
            let _ = ((l.v297.wrapping_add(61_i64)), l.v423);
            let _ = ((l.v297.wrapping_add(62_i64)), l.v284);
            let _ = ((l.v297.wrapping_add(63_i64)), l.v285);
            let _ = ((l.v297.wrapping_add(64_i64)), l.v448);
            let _ = ((l.v297.wrapping_add(65_i64)), l.v488);
            let _ = ((l.v297.wrapping_add(66_i64)), l.v489);
            let _ = ((l.v297.wrapping_add(67_i64)), l.v490);
            let _ = ((l.v297.wrapping_add(68_i64)), l.v491);
            let _ = ((l.v297.wrapping_add(69_i64)), l.v487);
            let _ = ((l.v297.wrapping_add(70_i64)), l.v486);
            let _ = ((l.v297.wrapping_add(71_i64)), l.v485);
            let _ = ((l.v297.wrapping_add(72_i64)), l.v484);
            let _ = ((l.v297.wrapping_add(73_i64)), l.v483);
            let _ = ((l.v297.wrapping_add(74_i64)), l.v482);
            let _ = ((l.v297.wrapping_add(75_i64)), l.v481);
            let _ = ((l.v297.wrapping_add(76_i64)), l.v480);
            let _ = ((l.v297.wrapping_add(77_i64)), l.v479);
            let _ = ((l.v297.wrapping_add(78_i64)), l.v478);
            let _ = ((l.v297.wrapping_add(79_i64)), l.v477);
            let _ = ((l.v297.wrapping_add(80_i64)), l.v476);
            let _ = ((l.v297.wrapping_add(81_i64)), l.v475);
            let _ = ((l.v297.wrapping_add(82_i64)), l.v474);
            let _ = ((l.v297.wrapping_add(83_i64)), l.v473);
            let _ = ((l.v297.wrapping_add(84_i64)), l.v472);
            let _ = ((l.v297.wrapping_add(85_i64)), l.v471);
            let _ = ((l.v297.wrapping_add(86_i64)), l.v470);
            let _ = ((l.v297.wrapping_add(87_i64)), l.v469);
            let _ = ((l.v297.wrapping_add(88_i64)), l.v468);
            let _ = ((l.v297.wrapping_add(89_i64)), l.v467);
            let _ = ((l.v297.wrapping_add(90_i64)), l.v466);
            let _ = ((l.v297.wrapping_add(91_i64)), l.v465);
            let _ = ((l.v297.wrapping_add(92_i64)), l.v464);
            let _ = ((l.v297.wrapping_add(93_i64)), l.v463);
            let _ = ((l.v297.wrapping_add(94_i64)), l.v462);
            let _ = ((l.v297.wrapping_add(95_i64)), l.v461);
            let _ = ((l.v297.wrapping_add(96_i64)), l.v460);
            let _ = ((l.v297.wrapping_add(97_i64)), l.v459);
            let _ = ((l.v297.wrapping_add(784_i64)), (l.v337 as i64));
            let _ = ((l.v297.wrapping_add(99_i64)), l.v293);
            let _ = ((l.v297.wrapping_add(100_i64)), l.v432);
            let _ = ((l.v297.wrapping_add(101_i64)), l.v293);
            let _ = ((l.v297.wrapping_add(102_i64)), l.v435);
            let _ = ((l.v297.wrapping_add(107_i64)), (l.v358 as i64));
            let _ = ((l.v297.wrapping_add(103_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(109_i64)), (l.v567 as i64));
            let _ = ((l.v297.wrapping_add(111_i64)), l.v447);
            let _ = ((l.v297.wrapping_add(28_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(58_i64)), (l.v408 as i64));
            let _ = ((l.v297.wrapping_add(59_i64)), (l.v566 as i64));
            let _ = ((l.v297.wrapping_add(120_i64)), l.v294);
            let _ = ((l.v297.wrapping_add(121_i64)), l.v431);
            let _ = ((l.v297.wrapping_add(122_i64)), l.v294);
            let _ = ((l.v297.wrapping_add(123_i64)), l.v446);
            let _ = ((l.v297.wrapping_add(31_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(64_i64)), (l.v430 as i64));
            let _ = ((l.v297.wrapping_add(65_i64)), (l.v295 as i64));
            l.v298 = ((l.v529 as i64) as u64);
            let _ = ((l.v297.wrapping_add(132_i64)), (l.v529 as i64));
            let _ = ((l.v297.wrapping_add(133_i64)), l.v528);
            let _ = ((l.v297.wrapping_add(134_i64)), (l.v298 as i64));
            let _ = ((l.v297.wrapping_add(135_i64)), l.v292);
            let _ = ((l.v297.wrapping_add(136_i64)), l.v416);
            let _ = ((l.v297.wrapping_add(137_i64)), l.v292);
            let _ = ((l.v297.wrapping_add(138_i64)), (l.v296 as i64));
            let _ = ((l.v297.wrapping_add(139_i64)), l.v417);
            let _ = ((l.v297.wrapping_add(140_i64)), (l.v296 as i64));
            l.v299 = l.v411;
            let _ = ((l.v297.wrapping_add(141_i64)), l.v411);
            let _ = ((l.v297.wrapping_add(142_i64)), l.v440);
            let _ = ((l.v297.wrapping_add(143_i64)), l.v299);
            l.v300 = l.v382;
            let _ = ((l.v297.wrapping_add(144_i64)), l.v382);
            let _ = ((l.v297.wrapping_add(145_i64)), l.v439);
            let _ = ((l.v297.wrapping_add(146_i64)), l.v300);
            l.v301 = ((l.v526 as i64) as u64);
            let _ = ((l.v297.wrapping_add(147_i64)), (l.v526 as i64));
            let _ = ((l.v297.wrapping_add(148_i64)), l.v438);
            let _ = ((l.v297.wrapping_add(149_i64)), (l.v301 as i64));
            l.v302 = l.v410;
            let _ = ((l.v297.wrapping_add(150_i64)), l.v410);
            let _ = ((l.v297.wrapping_add(151_i64)), l.v437);
            let _ = ((l.v297.wrapping_add(152_i64)), l.v302);
            let _ = ((l.v297.wrapping_add(153_i64)), l.v291);
            let _ = ((l.v297.wrapping_add(154_i64)), l.v436);
            let _ = ((l.v297.wrapping_add(155_i64)), l.v291);
            let _ = ((l.v297.wrapping_add(156_i64)), l.v290);
            let _ = ((l.v297.wrapping_add(157_i64)), l.v415);
            let _ = ((l.v297.wrapping_add(158_i64)), l.v290);
            let _ = ((l.v297.wrapping_add(159_i64)), l.v443);
            let _ = ((l.v297.wrapping_add(80_i64)), (l.v572 as i64));
            l.v303 = l.v442;
            let _ = ((l.v297.wrapping_add(162_i64)), l.v442);
            let _ = ((l.v297.wrapping_add(163_i64)), l.v414);
            let _ = ((l.v297.wrapping_add(164_i64)), l.v303);
            l.v304 = ((l.v503 as i64) as u64);
            let _ = ((l.v297.wrapping_add(165_i64)), (l.v503 as i64));
            let _ = ((l.v297.wrapping_add(166_i64)), l.v434);
            let _ = ((l.v297.wrapping_add(167_i64)), (l.v304 as i64));
            l.v305 = ((l.v504 as i64) as u64);
            let _ = ((l.v297.wrapping_add(168_i64)), (l.v504 as i64));
            let _ = ((l.v297.wrapping_add(169_i64)), l.v433);
            let _ = ((l.v297.wrapping_add(170_i64)), (l.v305 as i64));
            let _ = ((l.v297.wrapping_add(171_i64)), l.v441);
            let _ = ((l.v297.wrapping_add(86_i64)), (l.v571 as i64));
            l.v306 = ((l.v390 as i64) as u64);
            let _ = ((l.v297.wrapping_add(174_i64)), (l.v390 as i64));
            let _ = ((l.v297.wrapping_add(175_i64)), l.v413);
            let _ = ((l.v297.wrapping_add(176_i64)), (l.v306 as i64));
            l.v307 = l.v353;
            let _ = ((l.v297.wrapping_add(177_i64)), l.v353);
            let _ = ((l.v297.wrapping_add(178_i64)), (l.v419 as i64));
            let _ = ((l.v297.wrapping_add(179_i64)), l.v307);
            let _ = ((l.v297.wrapping_add(180_i64)), (l.v333 as i64));
            let _ = ((l.v297.wrapping_add(181_i64)), l.v420);
            let _ = ((l.v297.wrapping_add(182_i64)), (l.v333 as i64));
            l.v308 = ((l.v403 as i64) as u64);
            let _ = ((l.v297.wrapping_add(183_i64)), (l.v403 as i64));
            let _ = ((l.v297.wrapping_add(184_i64)), l.v402);
            let _ = ((l.v297.wrapping_add(185_i64)), (l.v308 as i64));
            let _ = ((l.v297.wrapping_add(186_i64)), l.v421);
            l.v309 = l.v361;
            let _ = ((l.v297.wrapping_add(187_i64)), l.v361);
            let _ = ((l.v297.wrapping_add(188_i64)), l.v401);
            let _ = ((l.v297.wrapping_add(189_i64)), l.v309);
            let _ = ((l.v297.wrapping_add(190_i64)), l.v335);
            let _ = ((l.v297.wrapping_add(191_i64)), (l.v570 as i64));
            l.v310 = l.v369;
            let _ = ((l.v297.wrapping_add(193_i64)), l.v369);
            let _ = ((l.v297.wrapping_add(194_i64)), l.v400);
            let _ = ((l.v297.wrapping_add(195_i64)), l.v310);
            let _ = ((l.v297.wrapping_add(196_i64)), l.v320);
            let _ = ((l.v297.wrapping_add(197_i64)), l.v399);
            let _ = ((l.v297.wrapping_add(198_i64)), l.v320);
            l.v311 = l.v354;
            let _ = ((l.v297.wrapping_add(199_i64)), l.v354);
            let _ = ((l.v297.wrapping_add(200_i64)), l.v398);
            let _ = ((l.v297.wrapping_add(201_i64)), l.v311);
            l.v312 = ((l.v424 as i64) as u64);
            let _ = ((l.v297.wrapping_add(202_i64)), (l.v424 as i64));
            let _ = ((l.v297.wrapping_add(203_i64)), l.v397);
            let _ = ((l.v297.wrapping_add(204_i64)), (l.v312 as i64));
            l.v313 = l.v350;
            let _ = ((l.v297.wrapping_add(205_i64)), l.v350);
            let _ = ((l.v297.wrapping_add(206_i64)), l.v396);
            let _ = ((l.v297.wrapping_add(207_i64)), l.v313);
            let _ = ((l.v297.wrapping_add(208_i64)), l.v323);
            let _ = ((l.v297.wrapping_add(209_i64)), l.v395);
            let _ = ((l.v297.wrapping_add(210_i64)), l.v323);
            l.v314 = ((l.v422 as i64) as u64);
            let _ = ((l.v297.wrapping_add(211_i64)), (l.v422 as i64));
            let _ = ((l.v297.wrapping_add(212_i64)), l.v384);
            let _ = ((l.v297.wrapping_add(213_i64)), (l.v314 as i64));
            let _ = ((l.v297.wrapping_add(214_i64)), (l.v51 as i64));
            let _ = ((l.v297.wrapping_add(215_i64)), l.v394);
            let _ = ((l.v297.wrapping_add(216_i64)), (l.v51 as i64));
            let _ = ((l.v297.wrapping_add(217_i64)), (l.v21 as i64));
            let _ = ((l.v297.wrapping_add(218_i64)), l.v393);
            let _ = ((l.v297.wrapping_add(219_i64)), (l.v21 as i64));
            let _ = ((l.v297.wrapping_add(220_i64)), (l.a1 as i64));
            let _ = ((l.v297.wrapping_add(221_i64)), l.v392);
            let _ = ((l.v297.wrapping_add(222_i64)), (l.a1 as i64));
            let _ = ((l.v297.wrapping_add(223_i64)), (l.v71 as i64));
            let _ = ((l.v297.wrapping_add(224_i64)), l.v391);
            let _ = ((l.v297.wrapping_add(225_i64)), (l.v71 as i64));
            let _ = ((l.v297.wrapping_add(226_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(230_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(234_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(238_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(242_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(246_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(250_i64)), 0_i64);
            let _ = ((l.v297.wrapping_add(127_i64)), (l.v558 as i64));
            let _ = ((l.v297.wrapping_add(256_i64)), l.v559);
            let _ = ((l.v297.wrapping_add(2056_i64)), (l.v341 as i64));
            let _ = ((l.v297.wrapping_add(2057_i64)), (l.v340 as i64));
            let _ = ((l.v297.wrapping_add(2058_i64)), (l.v339 as i64));
            let _ = ((l.v297.wrapping_add(2059_i64)), (l.v338 as i64));
            let _ = ((l.v297.wrapping_add(2060_i64)), l.v352);
            let _ = ((l.v297.wrapping_add(258_i64)), l.result);
            let _ = ((l.v297.wrapping_add(259_i64)), l.v268);
            l._ret = l.result;
            return None;
        }
        1312 => {
            return Some(1313);
        }
        1313 => {
            return Some(1314);
        }
        1314 => {
            return None;
        }
        _ => None,
    }
}

// evidence=ida-playable | addr=0x6e9820 | size=25631B | source=crates/kr-data/src/fetch.rs:?
#[allow(unused_variables, unused_assignments, unused_mut, unreachable_code, unused_parens, dead_code, unreachable_patterns)]
pub fn sub_6e9820(mut a1: u64, mut a2: u64) -> i64 {
    let mut l = Locals6E9820 {
        a1,
        a2,
        result: 0_i64,
        src: 0_i64,
        v10: 0_i64,
        v100: 0_i64,
        v101: 0_u64,
        v102: 0_u64,
        v103: 0_u64,
        v104: 0_u64,
        v105: 0_u64,
        v106: 0_u64,
        v107: 0_u64,
        v108: 0_u64,
        v109: 0_u64,
        v11: 0_i64,
        v110: 0_i64,
        v111: 0_u64,
        v112: 0_i64,
        v113: 0_u64,
        v114: 0_i64,
        v115: 0_i64,
        v116: 0_i64,
        v117: 0_i64,
        v118: 0_i64,
        v119: 0_i64,
        v12: 0_i8,
        v120: 0_i64,
        v121: 0_i128,
        v122: 0_i64,
        v123: 0_i64,
        v124: 0_i64,
        v125: 0_u64,
        v126: 0_u64,
        v127: 0_u64,
        v128: 0_i64,
        v129: 0_i64,
        v13: 0_i64,
        v130: 0_i64,
        v131: 0_i64,
        v132: 0_i64,
        v133: 0_i64,
        v134: 0_i64,
        v135: 0_u64,
        v136: 0_u64,
        v137: 0_u64,
        v138: 0_u64,
        v139: 0_u64,
        v14: 0_i64,
        v140: 0_u64,
        v141: 0_u64,
        v142: 0_u64,
        v143: 0_u64,
        v144: 0_u64,
        v145: 0_u64,
        v146: 0_i64,
        v147: 0_u64,
        v148: 0_i64,
        v149: 0_u64,
        v15: 0_i64,
        v150: 0_i64,
        v151: 0_i64,
        v152: 0_i64,
        v153: 0_i64,
        v154: 0_i64,
        v155: 0_i64,
        v156: 0_i64,
        v157: 0_i64,
        v158: 0_i64,
        v159: 0_i128,
        v16: 0_i64,
        v160: 0_i64,
        v161: 0_i64,
        v162: 0_i64,
        v163: 0_i64,
        v164: 0_u64,
        v165: 0_u64,
        v166: 0_u64,
        v167: 0_i64,
        v168: 0_i64,
        v169: 0_i64,
        v17: 0_i64,
        v170: 0_i64,
        v171: 0_u64,
        v172: 0_i64,
        v173: 0_i64,
        v174: 0_i64,
        v175: 0_u64,
        v176: 0_i64,
        v177: 0_i64,
        v178: 0_i64,
        v179: 0_i64,
        v18: 0_i64,
        v180: 0_i64,
        v181: 0_i64,
        v182: 0_i64,
        v183: 0_u64,
        v184: 0_i64,
        v185: 0_i64,
        v186: 0_u64,
        v187: 0_i64,
        v188: 0_i8,
        v189: 0_i64,
        v19: 0_i8,
        v190: 0_i64,
        v191: 0_i8,
        v192: 0_i64,
        v193: 0_i64,
        v194: 0_i64,
        v195: 0_i64,
        v196: 0_i64,
        v197: 0_i64,
        v198: 0_i8,
        v199: 0_i64,
        v2: 0_u64,
        v20: 0_i8,
        v200: 0_i64,
        v201: 0_i64,
        v202: 0_i64,
        v203: 0_i64,
        v204: 0_u64,
        v205: 0_i64,
        v206: 0_u64,
        v207: 0_i64,
        v208: 0_u64,
        v209: 0_i64,
        v21: 0_u64,
        v210: 0_i64,
        v211: 0_i64,
        v212: 0_i64,
        v213: 0_i64,
        v214: 0_i64,
        v215: 0_u64,
        v216: 0_u64,
        v217: 0_i64,
        v218: 0_i64,
        v219: 0_i64,
        v22: 0_i64,
        v220: 0_i64,
        v221: 0_i64,
        v222: 0_i64,
        v223: 0_i64,
        v224: 0_i64,
        v225: 0_i64,
        v226: 0_u64,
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
        v239: 0_i64,
        v24: 0_i64,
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
        v25: 0_i8,
        v250: 0_i64,
        v251: 0_i64,
        v252: 0_i64,
        v253: 0_i64,
        v254: 0_i64,
        v255: 0_i64,
        v256: 0_i64,
        v257: 0_i64,
        v258: 0_i64,
        v259: 0_i64,
        v26: 0_i64,
        v260: 0_i64,
        v261: 0_i64,
        v262: 0_i64,
        v263: 0_i64,
        v264: 0_i64,
        v265: 0_i64,
        v266: 0_i64,
        v267: 0_i64,
        v268: 0_i64,
        v269: 0_i64,
        v27: 0_i64,
        v270: 0_i64,
        v271: 0_i64,
        v272: 0_i64,
        v273: 0_i64,
        v274: 0_i64,
        v275: 0_i64,
        v276: 0_i64,
        v277: 0_i64,
        v278: 0_i64,
        v279: 0_i64,
        v28: 0_i8,
        v280: 0_i64,
        v281: 0_i64,
        v282: 0_i64,
        v283: 0_i64,
        v284: 0_i64,
        v285: 0_i64,
        v286: 0_i64,
        v287: 0_i64,
        v289: 0_i64,
        v29: 0_i64,
        v290: 0_i64,
        v291: 0_i64,
        v292: 0_i64,
        v293: 0_i64,
        v294: 0_i64,
        v295: 0_i128,
        v296: 0_u64,
        v297: 0_i64,
        v298: 0_u64,
        v299: 0_i64,
        v30: 0_i64,
        v300: 0_i64,
        v301: 0_u64,
        v302: 0_i64,
        v303: 0_i64,
        v304: 0_u64,
        v305: 0_u64,
        v306: 0_u64,
        v307: 0_i64,
        v308: 0_u64,
        v309: 0_i64,
        v31: 0_i64,
        v310: 0_i64,
        v311: 0_i64,
        v312: 0_u64,
        v313: 0_i64,
        v314: 0_u64,
        v315: 0_i64,
        v316: 0.0_f64,
        v317: 0_i64,
        v318: 0_u64,
        v319: 0_u64,
        v32: 0_i64,
        v320: 0_i64,
        v321: 0_u64,
        v322: 0_i64,
        v323: 0_i64,
        v324: 0_i64,
        v325: 0_i8,
        v326: 0_i64,
        v327: 0_i64,
        v328: 0_i64,
        v329: 0_i64,
        v33: 0_i64,
        v330: 0_u64,
        v331: 0_u64,
        v332: 0_i64,
        v333: 0_u64,
        v334: 0_i128,
        v335: 0_i64,
        v336: 0_u64,
        v337: 0_i8,
        v338: 0_i8,
        v339: 0_i8,
        v34: 0_i64,
        v340: 0_i8,
        v341: 0_i8,
        v342: 0_i64,
        v343: 0_i64,
        v344: 0_i64,
        v345: 0_i64,
        v346: 0_i64,
        v347: 0_i64,
        v348: 0_i64,
        v35: 0_i64,
        v350: 0_i64,
        v351: 0_i64,
        v352: 0_i64,
        v353: 0_i64,
        v354: 0_i64,
        v355: 0_i64,
        v356: 0_i64,
        v358: 0_i128,
        v36: 0_i64,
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
        v385: 0_u64,
        v387: 0_i64,
        v388: 0_i64,
        v389: 0_i64,
        v39: 0_i64,
        v390: 0_u64,
        v391: 0_i64,
        v392: 0_i64,
        v393: 0_i64,
        v394: 0_i64,
        v395: 0_i64,
        v396: 0_i64,
        v397: 0_i64,
        v398: 0_i64,
        v399: 0_i64,
        v4: 0_u64,
        v40: 0_i64,
        v400: 0_i64,
        v401: 0_i64,
        v402: 0_i64,
        v403: 0_u64,
        v404: 0_i64,
        v405: 0_u64,
        v406: 0_i64,
        v408: 0_i128,
        v41: 0_i64,
        v410: 0_i64,
        v411: 0_i64,
        v412: 0_i64,
        v413: 0_i64,
        v414: 0_i64,
        v415: 0_i64,
        v416: 0_i64,
        v417: 0_i64,
        v418: 0_i64,
        v419: 0_u64,
        v42: 0_i64,
        v420: 0_i64,
        v421: 0_i64,
        v422: 0_u64,
        v423: 0_i64,
        v424: 0_u64,
        v425: 0_i64,
        v43: 0_i64,
        v430: 0_i128,
        v431: 0_i64,
        v432: 0_i64,
        v433: 0_i64,
        v434: 0_i64,
        v435: 0_i64,
        v436: 0_i64,
        v437: 0_i64,
        v438: 0_i64,
        v439: 0_i64,
        v44: 0_i64,
        v440: 0_i64,
        v441: 0_i64,
        v442: 0_i64,
        v443: 0_i64,
        v444: 0_u64,
        v445: 0_i64,
        v446: 0_i64,
        v447: 0_i64,
        v448: 0_i64,
        v449: 0_i64,
        v45: 0_i64,
        v450: 0_i64,
        v456: 0_i128,
        v459: 0_i64,
        v46: 0_i64,
        v460: 0_i64,
        v461: 0_i64,
        v462: 0_i64,
        v463: 0_i64,
        v464: 0_i64,
        v465: 0_i64,
        v466: 0_i64,
        v467: 0_i64,
        v468: 0_i64,
        v469: 0_i64,
        v47: 0_i64,
        v470: 0_i64,
        v471: 0_i64,
        v472: 0_i64,
        v473: 0_i64,
        v474: 0_i64,
        v475: 0_i64,
        v476: 0_i64,
        v477: 0_i64,
        v478: 0_i64,
        v479: 0_i64,
        v48: 0_i64,
        v480: 0_i64,
        v481: 0_i64,
        v482: 0_i64,
        v483: 0_i64,
        v484: 0_i64,
        v485: 0_i64,
        v486: 0_i64,
        v487: 0_i64,
        v488: 0_i64,
        v489: 0_i64,
        v49: 0_i64,
        v490: 0_i64,
        v491: 0_i64,
        v492: 0_i64,
        v493: 0_i64,
        v494: 0_i64,
        v495: 0_i64,
        v496: 0_i64,
        v497: 0_i64,
        v498: 0_i64,
        v499: 0_i64,
        v5: 0_i64,
        v50: 0_i64,
        v500: 0_i64,
        v501: 0_i64,
        v502: 0_i64,
        v503: 0_u64,
        v504: 0_u64,
        v505: 0_i64,
        v506: 0_i64,
        v507: 0_i64,
        v508: 0_i64,
        v509: 0_i64,
        v51: 0_u64,
        v510: 0_i64,
        v511: 0_i64,
        v512: 0_i64,
        v513: 0_i64,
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
        v526: 0_u64,
        v527: 0_i64,
        v528: 0_i64,
        v529: 0_u64,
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
        v539: 0_i64,
        v54: 0_i64,
        v540: 0_i64,
        v541: 0_i64,
        v542: 0_i64,
        v543: 0_i64,
        v544: 0_i64,
        v545: 0_i64,
        v546: 0_i64,
        v547: 0_i64,
        v548: 0_i64,
        v549: 0_i64,
        v55: 0_i64,
        v550: 0_i64,
        v551: 0_i64,
        v552: 0_i64,
        v553: 0_i64,
        v554: 0_i64,
        v555: 0_i64,
        v556: 0_i64,
        v557: 0_i64,
        v558: 0_i128,
        v559: 0_i64,
        v56: 0_i64,
        v560: 0_i128,
        v561: 0_i64,
        v562: 0_u64,
        v563: 0_i64,
        v564: 0_u64,
        v565: 0_i64,
        v566: 0_i128,
        v567: 0_i128,
        v57: 0_i64,
        v570: 0_i128,
        v571: 0_i128,
        v572: 0_i128,
        v573: 0_i64,
        v574: 0_i128,
        v575: 0_i64,
        v576: 0_i128,
        v577: 0_i64,
        v578: 0_i128,
        v58: 0_i64,
        v59: 0_i64,
        v6: 0_i64,
        v60: 0_i64,
        v61: 0_i64,
        v62: 0_i64,
        v63: 0_i32,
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
        v77: 0_i64,
        v78: 0_i64,
        v79: 0_i64,
        v8: false,
        v80: 0_i64,
        v81: 0_i64,
        v82: 0_i64,
        v83: 0_i64,
        v84: 0_i64,
        v85: 0_u32,
        v86: 0_i64,
        v87: 0_i64,
        v88: 0_i64,
        v89: 0_i64,
        v9: 0_u64,
        v90: 0_i64,
        v91: 0_u64,
        v92: 0_u64,
        v93: 0_u64,
        v94: 0_i64,
        v95: 0_i64,
        v96: 0_i64,
        v97: 0_i64,
        v98: 0_i64,
        v99: 0_i64,
        _ret: 0_i64,
    };
    let mut _pc: usize = 0;
    let mut _steps: u32 = 0;
    'cfg: loop {
        _steps = _steps.wrapping_add(1);
        if _steps > 100_000 { break 'cfg; }
        let next = match _pc / 40 {
            0 => sub_6e9820_part0(&mut l, _pc),
            1 => sub_6e9820_part1(&mut l, _pc),
            2 => sub_6e9820_part2(&mut l, _pc),
            3 => sub_6e9820_part3(&mut l, _pc),
            4 => sub_6e9820_part4(&mut l, _pc),
            5 => sub_6e9820_part5(&mut l, _pc),
            6 => sub_6e9820_part6(&mut l, _pc),
            7 => sub_6e9820_part7(&mut l, _pc),
            8 => sub_6e9820_part8(&mut l, _pc),
            9 => sub_6e9820_part9(&mut l, _pc),
            10 => sub_6e9820_part10(&mut l, _pc),
            11 => sub_6e9820_part11(&mut l, _pc),
            12 => sub_6e9820_part12(&mut l, _pc),
            13 => sub_6e9820_part13(&mut l, _pc),
            14 => sub_6e9820_part14(&mut l, _pc),
            15 => sub_6e9820_part15(&mut l, _pc),
            16 => sub_6e9820_part16(&mut l, _pc),
            17 => sub_6e9820_part17(&mut l, _pc),
            18 => sub_6e9820_part18(&mut l, _pc),
            19 => sub_6e9820_part19(&mut l, _pc),
            20 => sub_6e9820_part20(&mut l, _pc),
            21 => sub_6e9820_part21(&mut l, _pc),
            22 => sub_6e9820_part22(&mut l, _pc),
            23 => sub_6e9820_part23(&mut l, _pc),
            24 => sub_6e9820_part24(&mut l, _pc),
            25 => sub_6e9820_part25(&mut l, _pc),
            26 => sub_6e9820_part26(&mut l, _pc),
            27 => sub_6e9820_part27(&mut l, _pc),
            28 => sub_6e9820_part28(&mut l, _pc),
            29 => sub_6e9820_part29(&mut l, _pc),
            30 => sub_6e9820_part30(&mut l, _pc),
            31 => sub_6e9820_part31(&mut l, _pc),
            32 => sub_6e9820_part32(&mut l, _pc),
            _ => None,
        };
        match next {
            Some(n) => _pc = n,
            None => break 'cfg,
        }
    }
    l._ret
}
